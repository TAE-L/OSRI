//! Causal multi-head self-attention. Stage B07.

use burn::module::Module;
use burn::nn::{Linear, LinearConfig};
use burn::tensor::activation::softmax;
use burn::tensor::{Bool, Device, Tensor};

/// Settings for [`CausalSelfAttention`].
#[derive(Debug, Clone)]
pub struct CausalSelfAttentionConfig {
    pub d_model: usize,
    pub n_heads: usize,
}

impl CausalSelfAttentionConfig {
    /// # Panics
    /// If `d_model` is not divisible by `n_heads` (the plan: "any that divides width").
    pub fn init(&self, device: &Device) -> CausalSelfAttention {
        assert!(
            self.n_heads > 0 && self.d_model.is_multiple_of(self.n_heads),
            "d_model {} must be divisible by n_heads {}",
            self.d_model,
            self.n_heads
        );
        let proj = || LinearConfig::new(self.d_model, self.d_model).init(device);
        CausalSelfAttention {
            query: proj(),
            key: proj(),
            value: proj(),
            output: proj(),
            n_heads: self.n_heads,
        }
    }
}

/// Each position looks only at itself and earlier positions.
#[derive(Module, Debug)]
pub struct CausalSelfAttention {
    pub(crate) query: Linear,
    pub(crate) key: Linear,
    pub(crate) value: Linear,
    pub(crate) output: Linear,
    n_heads: usize,
}

impl CausalSelfAttention {
    /// `x` has shape `[batch, seq, d_model]`; the result has the same shape.
    pub fn forward(&self, x: Tensor<3>) -> Tensor<3> {
        let [batch, seq, d_model] = x.dims();
        let heads = self.n_heads;
        let head_dim = d_model / heads;
        let device = x.device();

        // [batch, seq, d_model] -> [batch, heads, seq, head_dim]
        let split = |t: Tensor<3>| t.reshape([batch, seq, heads, head_dim]).swap_dims(1, 2);
        let q = split(self.query.forward(x.clone()));
        let k = split(self.key.forward(x.clone()));
        let v = split(self.value.forward(x));

        let scores = q.matmul(k.swap_dims(2, 3)) / (head_dim as f32).sqrt();
        // `tril_mask` is true strictly above the diagonal, i.e. at future positions.
        let future = Tensor::<2, Bool>::tril_mask([seq, seq], 0, &device)
            .reshape([1, 1, seq, seq])
            .expand([batch, heads, seq, seq]);
        let weights = softmax(scores.mask_fill(future, f32::NEG_INFINITY), 3);

        let context = weights.matmul(v); // [batch, heads, seq, head_dim]
        let merged = context.swap_dims(1, 2).reshape([batch, seq, d_model]);
        self.output.forward(merged)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use burn::tensor::TensorData;

    const B: usize = 2;
    const S: usize = 6;
    const D: usize = 8;

    fn input(device: &Device, tweak: Option<(usize, f32)>) -> Tensor<3> {
        let mut values: Vec<f32> = (0..B * S * D)
            .map(|i| ((i * 37 % 17) as f32 - 8.0) / 8.0)
            .collect();
        if let Some((position, delta)) = tweak {
            for b in 0..B {
                for d in 0..D {
                    values[(b * S + position) * D + d] += delta;
                }
            }
        }
        Tensor::<3>::from_data(TensorData::new(values, [B, S, D]), device)
    }

    fn values(t: Tensor<3>) -> Vec<f32> {
        t.into_data().try_into_vec::<f32>().unwrap()
    }

    fn max_diff_at(a: &[f32], b: &[f32], position: usize) -> f32 {
        let mut worst = 0.0f32;
        for batch in 0..B {
            for d in 0..D {
                let i = (batch * S + position) * D + d;
                worst = worst.max((a[i] - b[i]).abs());
            }
        }
        worst
    }

    fn make() -> (CausalSelfAttention, Device) {
        let device = crate::cpu_device();
        let attention = CausalSelfAttentionConfig {
            d_model: D,
            n_heads: 2,
        }
        .init(&device);
        (attention, device)
    }

    #[test]
    fn output_shape_matches_input() {
        let (attention, device) = make();
        assert_eq!(attention.forward(input(&device, None)).dims(), [B, S, D]);
    }

    #[test]
    fn changing_a_future_position_does_not_change_earlier_outputs() {
        let (attention, device) = make();
        let base = values(attention.forward(input(&device, None)));
        let changed = values(attention.forward(input(&device, Some((S - 1, 5.0)))));
        for position in 0..S - 1 {
            assert!(
                max_diff_at(&base, &changed, position) < 1e-6,
                "position {position} was affected by a change at the last position"
            );
        }
        assert!(
            max_diff_at(&base, &changed, S - 1) > 1e-3,
            "the changed position itself should change"
        );
    }

    #[test]
    fn changing_an_early_position_does_change_later_outputs() {
        let (attention, device) = make();
        let base = values(attention.forward(input(&device, None)));
        let changed = values(attention.forward(input(&device, Some((0, 5.0)))));
        assert!(max_diff_at(&base, &changed, S - 1) > 1e-3);
    }

    #[test]
    #[should_panic(expected = "must be divisible")]
    fn heads_must_divide_width() {
        let _ = CausalSelfAttentionConfig {
            d_model: 10,
            n_heads: 3,
        }
        .init(&crate::cpu_device());
    }
}
