//! The tiny byte-level transformer: embedding, a stack of blocks and an output head. Stage B10.

use crate::block::{Block, BlockConfig};
use crate::embed::{ByteEmbedding, ByteEmbeddingConfig};
use burn::module::Module;
use burn::nn::{LayerNorm, LayerNormConfig, Linear, LinearConfig};
use burn::tensor::{Device, Int, Tensor};

/// Settings for [`Transformer`].
#[derive(Debug, Clone)]
pub struct TransformerConfig {
    pub vocab_size: usize,
    pub max_len: usize,
    pub d_model: usize,
    pub n_heads: usize,
    pub n_layers: usize,
    pub d_hidden: usize,
}

impl TransformerConfig {
    /// The ~1M parameter model used by the first stages (plan stage 1).
    pub fn tiny() -> Self {
        Self {
            vocab_size: 256,
            max_len: 128,
            d_model: 128,
            n_heads: 4,
            n_layers: 5,
            d_hidden: 512,
        }
    }

    pub fn init(&self, device: &Device) -> Transformer {
        let block = BlockConfig {
            d_model: self.d_model,
            n_heads: self.n_heads,
            d_hidden: self.d_hidden,
        };
        Transformer {
            embedding: ByteEmbeddingConfig {
                vocab_size: self.vocab_size,
                max_len: self.max_len,
                d_model: self.d_model,
            }
            .init(device),
            blocks: (0..self.n_layers).map(|_| block.init(device)).collect(),
            final_norm: LayerNormConfig::new(self.d_model).init(device),
            head: LinearConfig::new(self.d_model, self.vocab_size).init(device),
        }
    }
}

/// Token ids `[batch, seq]` in, scores for the next token `[batch, seq, vocab]` out.
#[derive(Module, Debug)]
pub struct Transformer {
    embedding: ByteEmbedding,
    blocks: Vec<Block>,
    final_norm: LayerNorm,
    head: Linear,
}

impl Transformer {
    pub fn forward(&self, ids: Tensor<2, Int>) -> Tensor<3> {
        let mut x = self.embedding.forward(ids);
        for block in &self.blocks {
            x = block.forward(x);
        }
        self.head.forward(self.final_norm.forward(x))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiny_model_has_about_one_million_parameters() {
        let model = TransformerConfig::tiny().init(&crate::cpu_device());
        // Hand count (d = 128, hidden = 512, 5 layers, vocab 256, positions 128):
        //   token embedding 256*128                      =    32,768
        //   position embedding 128*128                   =    16,384
        //   per block: 2 layer norms 2*(2*128)           =       512
        //              attention 4*(128*128 + 128)       =    66,048
        //              feed-forward (128*512+512)+(512*128+128) = 131,712
        //              total per block                   =   198,272  -> 5 blocks = 991,360
        //   final layer norm 2*128                       =       256
        //   output head 128*256 + 256                    =    33,024
        let expected = 32_768 + 16_384 + 991_360 + 256 + 33_024;
        assert_eq!(expected, 1_073_792);
        assert_eq!(model.num_params(), expected);
    }

    #[test]
    fn logits_have_shape_batch_seq_vocab() {
        let device = crate::cpu_device();
        let model = TransformerConfig::tiny().init(&device);
        let ids = Tensor::<2, Int>::from_ints([[1, 2, 3, 4, 5, 6], [7, 8, 9, 10, 11, 12]], &device);
        assert_eq!(model.forward(ids).dims(), [2, 6, 256]);
    }

    #[test]
    fn a_future_byte_cannot_change_earlier_logits() {
        let device = crate::cpu_device();
        let model = TransformerConfig::tiny().init(&device);
        let a = Tensor::<2, Int>::from_ints([[10, 20, 30, 40, 50]], &device);
        let b = Tensor::<2, Int>::from_ints([[10, 20, 30, 40, 99]], &device);
        let la = model.forward(a).into_data().try_into_vec::<f32>().unwrap();
        let lb = model.forward(b).into_data().try_into_vec::<f32>().unwrap();
        let v = 256;
        let worst = (0..4 * v)
            .map(|i| (la[i] - lb[i]).abs())
            .fold(0.0f32, f32::max);
        assert!(worst < 1e-5, "earlier logits moved by {worst}");
        let last = (4 * v..5 * v)
            .map(|i| (la[i] - lb[i]).abs())
            .fold(0.0f32, f32::max);
        assert!(last > 1e-3, "the last position should change");
    }
}
