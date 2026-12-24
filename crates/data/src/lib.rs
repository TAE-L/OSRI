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
}
