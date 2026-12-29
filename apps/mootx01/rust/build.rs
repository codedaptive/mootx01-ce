// build.rs — records which edition this binary is built as, for the
// required-model fetch's default repository (`required_models::Edition`).
//
// The edition comes from the edition boundary, not from a setting: the
// Enterprise tree carries the Enterprise-only package
// `packages/apple/MootFoundationModelsKit` (listed as Enterprise-only by the
// edition boundary); the Community tree does not. Keep this check in step with the
// Swift gate `#if canImport(MootFoundationModelsKit)`. A build outside the
// repository finds no marker and builds as Community, whose default is the
// public repository.
//
// A checkout's edition never changes, so the script reruns only when it changes.
use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let manifest = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default();
    let marker = Path::new(&manifest).join("../../../packages/apple/MootFoundationModelsKit/Package.swift");
    let edition = if marker.is_file() { "enterprise" } else { "community" };
    println!("cargo:rustc-env=MOOTX01_BUILD_EDITION={edition}");
}
