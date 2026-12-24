//! Position-wise feed-forward layer. Stage B08.

use burn::module::Module;
use burn::nn::{Linear, LinearConfig};
use burn::tensor::activation::gelu;
use burn::tensor::{Device, Tensor};

/// Settings for [`FeedForward`].
#[derive(Debug, Clone)]
pub struct FeedForwardConfig {
    pub d_model: usize,
    /// Width of the hidden layer, usually 4 times `d_model`.
    pub d_hidden: usize,
}

impl FeedForwardConfig {
    pub fn init(&self, device: &Device) -> FeedForward {
        FeedForward {
            up: LinearConfig::new(self.d_model, self.d_hidden).init(device),
            down: LinearConfig::new(self.d_hidden, self.d_model).init(device),
        }
    }
}

/// `down(gelu(up(x)))`, applied to every position on its own.
#[derive(Module, Debug)]
pub struct FeedForward {
    pub(crate) up: Linear,
    pub(crate) down: Linear,
}

impl FeedForward {
    /// `x` has shape `[batch, seq, d_model]`; the result has the same shape.
    pub fn forward(&self, x: Tensor<3>) -> Tensor<3> {
        self.down.forward(gelu(self.up.forward(x)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use burn::tensor::TensorData;

    fn make() -> (FeedForward, Device) {
        let device = crate::cpu_device();
        let ff = FeedForwardConfig {
            d_model: 8,
            d_hidden: 32,
        }
        .init(&device);
        (ff, device)
    }

    fn input(device: &Device, bump_position: Option<usize>) -> Tensor<3> {
        let (b, s, d) = (2, 4, 8);
        let mut values: Vec<f32> = (0..b * s * d)
            .map(|i| ((i * 13 % 11) as f32 - 5.0) / 5.0)
            .collect();
        if let Some(p) = bump_position {
            for batch in 0..b {
                for k in 0..d {
                    values[(batch * s + p) * d + k] += 3.0;
                }
            }
        }
        Tensor::<3>::from_data(TensorData::new(values, [b, s, d]), device)
    }

    #[test]
    fn output_shape_matches_input() {
        let (ff, device) = make();
        assert_eq!(ff.forward(input(&device, None)).dims(), [2, 4, 8]);
    }

    #[test]
    fn each_position_is_independent() {
        let (ff, device) = make();
        let a = ff
            .forward(input(&device, None))
            .into_data()
            .try_into_vec::<f32>()
            .unwrap();
        let b = ff
            .forward(input(&device, Some(2)))
            .into_data()
            .try_into_vec::<f32>()
            .unwrap();
        for batch in 0..2 {
            for position in 0..4 {
                let start = (batch * 4 + position) * 8;
                let same = a[start..start + 8] == b[start..start + 8];
                assert_eq!(same, position != 2, "position {position}");
            }
        }
    }
}
