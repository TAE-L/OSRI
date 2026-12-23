//! OSRI `server` crate. Placeholder created at stage A12; real code comes in later stages.

/// Name of this crate, used by the first smoke test.
pub fn name() -> &'static str {
    "server"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_its_name() {
        assert_eq!(name(), "server");
    }
}
