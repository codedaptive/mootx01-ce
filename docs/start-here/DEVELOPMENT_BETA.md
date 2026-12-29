# Evaluate a 1.2.x development build

The 1.2.x development line introduces `mootai`, the local model runner. To evaluate it, pin the checkout to a specific commit and record its full SHA with `git rev-parse HEAD`. Use a disposable estate or back up your estate before opening it. Include the commit and the output of `mootx01 --version` in any issue.

For a stable installation, follow the [published release](https://github.com/codedaptive/mootx01-ce/releases/latest) instructions. Links to `stable/1.1.x` describe the 1.1 line, not this development build.

From the root of the pinned checkout, build for your platform:

```bash
# macOS 27+ on Apple silicon
swift build -c release --package-path apps/mootx01 --product mootx01
SWIFT_BIN="$(swift build -c release --package-path apps/mootx01 --show-bin-path)"
"$SWIFT_BIN/mootx01" --version

# Rust — Linux or Windows
cargo build --locked --release --manifest-path apps/mootx01/rust/Cargo.toml
# Put the Cargo release output directory first on PATH for this session.
mootx01 --version
```

The public marketplace plugin follows stable. A plugin in a development checkout is not evidence of a release.

