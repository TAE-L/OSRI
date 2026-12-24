//! OSRI `data` crate: turns folders of files into training data.

use std::io;
use std::path::Path;

/// Name of this crate, used by the first smoke test.
pub fn name() -> &'static str {
    "data"
}

/// Read a whole file as bytes. Stage B03.
pub fn read_bytes(path: &Path) -> io::Result<Vec<u8>> {
    std::fs::read(path)
}

/// Cut one training example out of `bytes`: the input is `seq_len` bytes from `start`, and the
/// target is the same window shifted forward by one byte (next-byte prediction). Stage B04.
/// Returns `None` if the window and its extra target byte do not fit.
pub fn input_target_pair(bytes: &[u8], start: usize, seq_len: usize) -> Option<(&[u8], &[u8])> {
    let end = start.checked_add(seq_len)?;
    if seq_len == 0 || end.checked_add(1)? > bytes.len() {
        return None;
    }
    Some((&bytes[start..end], &bytes[start + 1..end + 1]))
}

/// A small deterministic random number generator (SplitMix64). The same seed always gives the
/// same numbers on every machine, which the plan needs for repeatable runs. Stage B05.
#[derive(Debug, Clone)]
pub struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    /// Start a generator from `seed`.
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    /// The next 64 random bits.
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number in `0..bound` (`bound` must be above zero). The tiny bias of the modulo is
    /// ignored because `bound` is far below 2^64 here.
    pub fn below(&mut self, bound: usize) -> usize {
        assert!(bound > 0, "bound must be above zero");
        (self.next_u64() % bound as u64) as usize
    }
}

/// One batch of examples: `batch_size` windows of `seq_len` input bytes and their targets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Batch {
    pub batch_size: usize,
    pub seq_len: usize,
    /// `batch_size * seq_len` input bytes, one window after another.
    pub inputs: Vec<u8>,
    /// Same shape as `inputs`, each window shifted forward by one byte.
    pub targets: Vec<u8>,
}

/// Pick `batch_size` random windows from `bytes` using `seed`. Returns `None` if the text is too
/// short for even one window. Stage B05.
pub fn fixed_batch(bytes: &[u8], batch_size: usize, seq_len: usize, seed: u64) -> Option<Batch> {
    if batch_size == 0 || seq_len == 0 || bytes.len() < seq_len + 1 {
        return None;
    }
    let last_start = bytes.len() - seq_len - 1;
    let mut rng = SplitMix64::new(seed);
    let mut inputs = Vec::with_capacity(batch_size * seq_len);
    let mut targets = Vec::with_capacity(batch_size * seq_len);
    for _ in 0..batch_size {
        let start = rng.below(last_start + 1);
        let (input, target) = input_target_pair(bytes, start, seq_len)?;
        inputs.extend_from_slice(input);
        targets.extend_from_slice(target);
    }
    Some(Batch {
        batch_size,
        seq_len,
        inputs,
        targets,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_its_name() {
        assert_eq!(name(), "data");
    }

    #[test]
    fn byte_count_equals_file_size() {
        let path = std::env::temp_dir().join(format!("osri_b03_{}.txt", std::process::id()));
        let text = "Hello, OSRI! Ünïcode counts bytes, not letters.\n";
        std::fs::write(&path, text).unwrap();
        let size = std::fs::metadata(&path).unwrap().len() as usize;
        let bytes = read_bytes(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        assert_eq!(bytes.len(), size);
        assert_eq!(bytes, text.as_bytes());
        assert!(
            bytes.len() > text.chars().count(),
            "non-ASCII letters take more than one byte"
        );
    }

    #[test]
    fn missing_file_is_an_error() {
        assert!(read_bytes(Path::new("/definitely/not/here.txt")).is_err());
    }

    #[test]
    fn target_is_input_shifted_by_one() {
        let (input, target) = input_target_pair(b"hello world", 0, 5).unwrap();
        assert_eq!(input, b"hello");
        assert_eq!(target, b"ello ");
        let (input, target) = input_target_pair(b"hello world", 6, 4).unwrap();
        assert_eq!(input, b"worl");
        assert_eq!(target, b"orld");
    }

    #[test]
    fn window_that_does_not_fit_is_none() {
        // 11 bytes: the last valid start for seq_len 5 is 5 (input 5..10, target 6..11).
        assert!(input_target_pair(b"hello world", 5, 5).is_some());
        assert!(input_target_pair(b"hello world", 6, 5).is_none());
        assert!(input_target_pair(b"hello world", 0, 0).is_none());
        assert!(input_target_pair(b"hello world", usize::MAX, 2).is_none());
    }

    const TEXT: &[u8] =
        b"It was the best of times, it was the worst of times, it was the age of wisdom.";

    #[test]
    fn splitmix64_matches_published_values() {
        // Reference values for seed 0 from the SplitMix64 reference implementation.
        let mut rng = SplitMix64::new(0);
        assert_eq!(rng.next_u64(), 0xE220_A839_7B1D_CDAF);
        assert_eq!(rng.next_u64(), 0x6E78_9E6A_A1B9_65F4);
    }

    #[test]
    fn same_seed_gives_the_same_batch() {
        let a = fixed_batch(TEXT, 4, 16, 42).unwrap();
        let b = fixed_batch(TEXT, 4, 16, 42).unwrap();
        assert_eq!(a, b);
        assert_eq!(a.inputs.len(), 4 * 16);
        assert_eq!(a.targets.len(), 4 * 16);
    }

    #[test]
    fn different_seed_gives_a_different_batch() {
        let a = fixed_batch(TEXT, 4, 16, 42).unwrap();
        let b = fixed_batch(TEXT, 4, 16, 43).unwrap();
        assert_ne!(a, b);
    }

    #[test]
    fn every_window_is_real_text_with_shifted_target() {
        let batch = fixed_batch(TEXT, 8, 10, 7).unwrap();
        for i in 0..batch.batch_size {
            let input = &batch.inputs[i * 10..(i + 1) * 10];
            let target = &batch.targets[i * 10..(i + 1) * 10];
            // Some position in the text must give exactly this input and this shifted target.
            let found = (0..=TEXT.len() - 11)
                .any(|s| &TEXT[s..s + 10] == input && &TEXT[s + 1..s + 11] == target);
            assert!(found, "row {i} is not a real window of the text");
        }
    }

    #[test]
    fn text_too_short_gives_none() {
        assert!(fixed_batch(b"abc", 1, 3, 1).is_none());
        assert!(fixed_batch(b"abcd", 1, 3, 1).is_some());
        assert!(fixed_batch(TEXT, 0, 3, 1).is_none());
    }
}
