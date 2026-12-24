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
}
