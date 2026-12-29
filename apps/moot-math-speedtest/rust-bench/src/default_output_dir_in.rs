use std::path::PathBuf;

/// Default results folder for a bench run, computed from the crate manifest
/// directory: `apps/moot-math-speedtest/results/<date>-<hw>/`.
///
/// `manifest_dir` is `rust-bench/` (`CARGO_MANIFEST_DIR`); one pop reaches the
/// lane root, which holds the tracked `results/` folder the README and
/// `submit-results.sh` name. The folder is not created here.
pub fn default_output_dir_in(manifest_dir: &str, date: &str, hw: &str) -> PathBuf {
    let mut p = PathBuf::from(manifest_dir);
    p.pop();
    p.push("results");
    p.push(format!("{}-{}", date, hw));
    p
}

#[cfg(test)]
mod tests;
