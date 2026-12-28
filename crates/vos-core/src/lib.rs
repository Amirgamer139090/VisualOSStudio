//! Shared domain primitives and contracts for Visual OS Studio.

/// Application-wide product identifier.
pub const PRODUCT_NAME: &str = "Visual OS Studio";

/// Current project manifest format version.
pub const PROJECT_FORMAT_VERSION: u32 = 1;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn product_identity_is_stable() {
        assert_eq!(PRODUCT_NAME, "Visual OS Studio");
    }

    #[test]
    fn initial_project_format_is_version_one() {
        assert_eq!(PROJECT_FORMAT_VERSION, 1);
    }
}
