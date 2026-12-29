use std::process;

pub(crate) fn parse_seed(s: &str) -> u64 {
    let s = s.strip_prefix("0x").unwrap_or(s);
    u64::from_str_radix(s, 16).unwrap_or_else(|e| {
        eprintln!("invalid seed: {e}");
        process::exit(2);
    })
}
