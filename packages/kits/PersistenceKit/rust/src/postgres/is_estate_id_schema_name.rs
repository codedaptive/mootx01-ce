pub fn is_estate_id_schema_name(name: &str) -> bool {
    let Some(hex) = name.strip_prefix("pk_") else {
        return false;
    };
    let bytes = hex.as_bytes();
    match bytes.len() {
        32 => bytes.iter().all(u8::is_ascii_hexdigit),
        36 => bytes.iter().enumerate().all(|(i, &b)| {
            if matches!(i, 8 | 13 | 18 | 23) {
                b == b'-'
            } else {
                b.is_ascii_hexdigit()
            }
        }),
        _ => false,
    }
}
