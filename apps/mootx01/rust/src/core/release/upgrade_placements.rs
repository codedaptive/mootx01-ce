use std::path::{Path, PathBuf};

pub fn upgrade_placements(
    new_binary: &Path,
    bin_dir: &Path,
    exe_suffix: &str,
    beside_exe: &[&str],
) -> Vec<(PathBuf, PathBuf)> {
    let mut placements = vec![(new_binary.to_path_buf(), bin_dir.join(format!("mootx01{exe_suffix}")))];
    let Some(dir) = new_binary.parent() else {
        return placements;
    };
    let mootai = format!("mootai{exe_suffix}");
    let siblings = std::iter::once(mootai.as_str()).chain(beside_exe.iter().copied());
    placements.extend(
        siblings
            .filter(|name| dir.join(name).is_file())
            .map(|name| (dir.join(name), bin_dir.join(name))),
    );
    placements
}

#[cfg(test)]
#[path = "upgrade_placements_tests.rs"]
mod tests;
