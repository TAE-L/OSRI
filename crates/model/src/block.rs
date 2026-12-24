//! One transformer block: attention and feed-forward, each with normalisation and a residual
//! connection (pre-norm). Stage B09.

use crate::attention::{CausalSelfAttention, CausalSelfAttentionConfig};
use crate::feed_forward::{FeedForward, FeedForwardConfig};
use burn::module::Module;
use burn::nn::{LayerNorm, LayerNormConfig};
use burn::tensor::{Device, Tensor};

/// Settings for [`Block`].
#[derive(Debug, Clone)]
pub struct BlockConfig {
    pub d_model: usize,
    pub n_heads: usize,
    pub d_hidden: usize,
}

impl BlockConfig {
    pub fn init(&self, device: &Device) -> Block {
        Block {
            norm1: LayerNormConfig::new(self.d_model).init(device),
            attention: CausalSelfAttentionConfig {
                d_model: self.d_model,
                n_heads: self.n_heads,
            }
            .init(device),
            norm2: LayerNormConfig::new(self.d_model).init(device),
            feed_forward: FeedForwardConfig {
                d_model: self.d_model,
                d_hidden: self.d_hidden,
            }
            .init(device),
        }
    }
}

/// `x + attention(norm(x))`, then `x + feed_forward(norm(x))`.
#[derive(Module, Debug)]
pub struct Block {
    norm1: LayerNorm,
    attention: CausalSelfAttention,
    norm2: LayerNorm,
    feed_forward: FeedForward,
}

impl Block {
    /// `x` has shape `[batch, seq, d_model]`; the result has the same shape.
    pub fn forward(&self, x: Tensor<3>) -> Tensor<3> {
        let x = x.clone() + self.attention.forward(self.norm1.forward(x));
        x.clone() + self.feed_forward.forward(self.norm2.forward(x))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use burn::tensor::TensorData;

    fn config() -> BlockConfig {
        BlockConfig {
            d_model: 8,
            n_heads: 2,
            d_hidden: 32,
        }
    }

    fn input(device: &Device) -> Tensor<3> {
        let (b, s, d) = (2, 5, 8);
        let values: Vec<f32> = (0..b * s * d)
            .map(|i| ((i * 29 % 23) as f32 - 11.0) / 11.0)
            .collect();
        Tensor::<3>::from_data(TensorData::new(values, [b, s, d]), device)
    }

    fn all_finite(t: Tensor<3>) -> bool {
        t.into_data()
            .try_into_vec::<f32>()
            .unwrap()
            .iter()
            .all(|v| v.is_finite())
    }

    #[test]
    fn output_shape_matches_input() {
        let device = crate::cpu_device();
        let block = config().init(&device);
        assert_eq!(block.forward(input(&device)).dims(), [2, 5, 8]);
    }

    #[test]
    fn gradients_are_finite_and_reach_every_part() {
        let device = crate::cpu_device().autodiff();
        let block = config().init(&device);
        let x = input(&device).require_grad();
        let loss = block.forward(x.clone()).powf_scalar(2.0).sum();
        let grads = loss.backward();

        let grad_of_input = x.grad(&grads).expect("input gradient");
        assert!(all_finite(grad_of_input.clone()));
        assert!(grad_of_input.abs().sum().into_scalar::<f32>() > 0.0);

        let parts = [
            ("query", block.attention.query.weight.grad(&grads)),
            ("output", block.attention.output.weight.grad(&grads)),
            ("ff up", block.feed_forward.up.weight.grad(&grads)),
            ("ff down", block.feed_forward.down.weight.grad(&grads)),
        ];
        for (name, grad) in parts {
            let grad = grad.unwrap_or_else(|| panic!("no gradient for {name}"));
            let values = grad.into_data().try_into_vec::<f32>().unwrap();
            assert!(values.iter().all(|v| v.is_finite()), "{name} not finite");
            assert!(values.iter().any(|v| *v != 0.0), "{name} is all zero");
        }
    }
}
