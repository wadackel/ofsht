//! Terminal display width helpers for column alignment

use unicode_width::UnicodeWidthStr;

/// Number of terminal columns `text` occupies (wide characters count as two)
#[must_use]
pub fn display_width(text: &str) -> usize {
    UnicodeWidthStr::width(text)
}

/// Spaces needed to pad `text` to `target` terminal columns
#[must_use]
pub fn padding_to(text: &str, target: usize) -> String {
    " ".repeat(target.saturating_sub(display_width(text)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_wide_characters_as_two_columns() {
        assert_eq!(display_width("abc"), 3);
        assert_eq!(display_width("テスト"), 6);
        assert_eq!(display_width("a日b"), 4);
    }

    #[test]
    fn padding_uses_display_width_not_bytes() {
        assert_eq!(padding_to("テスト", 8), "  ");
        assert_eq!(padding_to("abc", 5), "  ");
        assert_eq!(padding_to("abcdef", 3), "");
    }
}
