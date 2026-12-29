pub(crate) fn usage() -> ! {
    eprintln!("usage: catalog-bench --vectors <dir> [--primitive <name>] [--out <path>] [--quick]");
    eprintln!("Default output: apps/moot-math-speedtest/results/<date>-<hw>/catalog-rust.json");
    std::process::exit(2)
}
