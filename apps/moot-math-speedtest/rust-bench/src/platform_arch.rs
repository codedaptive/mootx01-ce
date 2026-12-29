/// Compile-target architecture, spelled the way SCHEMA.md's `platform.arch`
/// requires: `aarch64` or `x86_64`.
pub fn platform_arch() -> &'static str {
    std::env::consts::ARCH
}

#[cfg(test)]
mod tests;
