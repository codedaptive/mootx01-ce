use std::process;

pub(crate) fn parse_seed(s: &str) -> u64 {
    let s = s.trim_start_matches("0x").trim_start_matches("0X");
    u64::from_str_radix(s, 16).unwrap_or_else(|_| {
        eprintln!("bad seed: {}", s);
        process::exit(2)
    })
}
