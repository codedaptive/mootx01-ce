//! Static dashboard assets: the allow-list, the atlas modules and 404 off it.

use super::support::{get, started_host};

// ───────────────────────────── static serving ──────────────────────────────

#[test]
fn static_assets_serve_from_allowlist() {
    let mut host = started_host();
    let port = host.bound_http_port();
    let (status, body) = get(port, "/");
    assert!(status.contains("200"));
    assert!(body.contains("<!DOCTYPE html>") || body.contains("<html"));
    // app.css with a cache-busting query resolves.
    let (css_status, _css) = get(port, "/app.css?v=25");
    assert!(css_status.contains("200"));
    let (js_status, _js) = get(port, "/app.js?v=26");
    assert!(js_status.contains("200"));
    // A module atlas.list names is served; any other path under /atlas/ is 404.
    let (atlas_status, atlas) = get(port, "/atlas/atlasSquarify.mjs?v=1");
    assert!(atlas_status.contains("200"));
    assert_eq!(atlas, include_str!("../../../../Sources/MootManager/DashboardAssets/atlas/atlasSquarify.mjs"));
    let (unlisted, _body) = get(port, "/atlas/x.mjs");
    assert!(unlisted.contains("404"));
    // An off-allowlist path is 404 (no traversal).
    let (nf, _b) = get(port, "/../etc/passwd");
    assert!(nf.contains("404"));
    host.stop();
}
