// static_assets.rs — the read-plane dashboard assets served over loopback HTTP.
//
// The moot-mgr read-plane dashboard's HTML/CSS/JS, served by the resident host
// from the loopback HTTP listener so the host ships as one self-contained binary
// with NO filesystem static-root.
//
// ── Language-neutral content (NOT transcribed) ────────────────────────────────
// The dashboard assets are vanilla HTML/CSS/JS — language-neutral content the
// host SERVES, not Rust the host RUNS. index.html, app.css, three.min.js and
// OrbitControls.js are embedded via `include_str!` from their editable source files
// in apps/moot-mgr/Sources/MootManager/DashboardAssets/. app.js is the composition
// build.rs makes of the parts DashboardAssets/app.parts lists, and the modules under
// atlas/ and area/ are the files DashboardAssets/atlas.list lists, each served at
// "/" + its entry;
// build.rs reads both lists by the same rules as the Swift port's
// gen_static_assets.sh, so the served bytes cannot drift from the lists or from the
// Swift copy (S-554).
//
// Because lookups go through an allow-list (`asset_for`: the fixed names plus the
// atlas.list modules) rather than mapping a request path onto a directory, there
// is no path-traversal surface: an arbitrary path returns `None` and the caller
// answers 404.

// `Asset` and the allow-list lookup `asset_for` (with the embedded bodies) are their own files.
mod asset;
mod asset_for;

pub use asset::Asset;
pub use asset_for::asset_for;
