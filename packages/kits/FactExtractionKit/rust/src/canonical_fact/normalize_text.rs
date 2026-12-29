use unicode_normalization::UnicodeNormalization;

pub fn normalize_text(value: &str) -> String {
    value.nfc().filter(|character| !character.is_control() || character.is_whitespace())
        .collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ")
}
