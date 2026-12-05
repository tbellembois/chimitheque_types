#[cfg(test)]
mod tests {
    #![allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::too_many_lines
    )]

    use crate::productdisposalcomment::*;

    #[test]
    fn test_sanitize_and_validate() {
        for mut value in [None, Some(String::new()), Some("   ".to_string())] {
            sanitize_and_validate(&mut value).unwrap();
            assert_eq!(value, None);
        }

        let mut value = Some("  some   text \r\n second line ".to_string());
        sanitize_and_validate(&mut value).unwrap();
        assert_eq!(value.as_deref(), Some("some text\nsecond line"));
    }
}
