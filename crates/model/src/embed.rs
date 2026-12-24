//! Byte embedding with learned position embeddings. Stage B06.

use burn::module::Module;
use burn::nn::{Embedding, EmbeddingConfig};
use burn::tensor::{Device, Int, Tensor};

/// Settings for [`ByteEmbedding`].
#[derive(Debug, Clone)]
pub struct ByteEmbeddingConfig {
    /// Number of distinct tokens. 256 for raw bytes.
    pub vocab_size: usize,
    /// Longest sequence the position table can handle.
    pub max_len: usize,
    /// Width of every vector.
    pub d_model: usize,
}

impl ByteEmbeddingConfig {
    pub fn init(&self, device: &Device) -> ByteEmbedding {
        ByteEmbedding {
            token: EmbeddingConfig::new(self.vocab_size, self.d_model).init(device),
            position: EmbeddingConfig::new(self.max_len, self.d_model).init(device),
            max_len: self.max_len,
        }
    }
}

/// Turns token ids `[batch, seq]` into vectors `[batch, seq, d_model]` by adding a token vector
/// and a learned vector for the position.
#[derive(Module, Debug)]
pub struct ByteEmbedding {
    token: Embedding,
    position: Embedding,
    max_len: usize,
}

impl ByteEmbedding {
    pub fn forward(&self, ids: Tensor<2, Int>) -> Tensor<3> {
        let [_batch, seq] = ids.dims();
        assert!(
            seq <= self.max_len,
            "sequence length {seq} is longer than max_len {}",
            self.max_len
        );
        let device = ids.device();
        let positions = Tensor::<1, Int>::arange(0..seq as i64, &device).reshape([1, seq]);
        // The position vectors have batch size 1 and are broadcast over the batch.
        self.token.forward(ids) + self.position.forward(positions)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make() -> (ByteEmbedding, Device) {
        let device = crate::cpu_device();
        let config = ByteEmbeddingConfig {
            vocab_size: 256,
            max_len: 16,
            d_model: 32,
        };
        (config.init(&device), device)
    }

    #[test]
    fn output_shape_is_batch_seq_width() {
        let (embedding, device) = make();
        let ids = Tensor::<2, Int>::from_ints([[1, 2, 3, 4, 5], [6, 7, 8, 9, 10]], &device);
        assert_eq!(embedding.forward(ids).dims(), [2, 5, 32]);
    }

    #[test]
    fn position_changes_the_vector_and_batch_row_does_not() {
        let (embedding, device) = make();
        // The same byte (65) at positions 0 and 1, in two identical rows.
        let ids = Tensor::<2, Int>::from_ints([[65, 65], [65, 65]], &device);
        let out = embedding
            .forward(ids)
            .into_data()
            .try_into_vec::<f32>()
            .unwrap();
        let (row0, row1) = out.split_at(2 * 32);
        assert_eq!(row0, row1, "identical rows must give identical vectors");
        assert_ne!(&row0[..32], &row0[32..], "position 0 and 1 must differ");
    }

    #[test]
    #[should_panic(expected = "longer than max_len")]
    fn too_long_sequence_is_rejected() {
        let (embedding, device) = make();
        let ids = Tensor::<2, Int>::zeros([1, 17], &device);
        let _ = embedding.forward(ids);
    }
}
