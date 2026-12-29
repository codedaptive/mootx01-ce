pub fn release_asset_name(version: &str, os: &str, arch: &str) -> String {
    let ext = if os == "windows" { "zip" } else { "tar.gz" };
    format!("mootx01-{version}-{os}-{arch}.{ext}")
}

#[cfg(test)]
#[path = "release_asset_name_tests.rs"]
mod tests;
