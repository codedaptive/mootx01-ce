pub(crate) fn usage() -> ! {
    eprintln!("usage: fdc-bench [--out <path>] [--quick]");
    eprintln!("Default output: apps/moot-math-speedtest/results/<date>-<hw>/fdc-rust.json");
    std::process::exit(2)
}
