// `asset_for`: the allow-list lookup, and the asset bodies it serves, embedded at build time.
// The `include_str!` paths are relative to this file, src/static_assets/asset_for.rs.

use super::Asset;

/// The dashboard index page, embedded from its editable source file.
const INDEX_HTML: &str =
    include_str!("../../../Sources/MootManager/DashboardAssets/index.html");
/// The dashboard stylesheet.
const APP_CSS: &str = include_str!("../../../Sources/MootManager/DashboardAssets/app.css");
/// The dashboard logic: composed by build.rs from the parts app.parts lists.
const APP_JS: &str = include_str!(concat!(env!("OUT_DIR"), "/app.js"));
/// Three.js r170 — vendored WebGL rendering library (MIT, mrdoob/three.js).
const THREE_JS: &str = include_str!("../../../Sources/MootManager/DashboardAssets/three.min.js");
/// OrbitControls addon from Three.js — pan/zoom/orbit camera interaction.
const ORBIT_CONTROLS_JS: &str =
    include_str!("../../../Sources/MootManager/DashboardAssets/OrbitControls.js");
// `ATLAS_MODULES`: each atlas.list entry's route ("/" + entry) and the file's text.
include!(concat!(env!("OUT_DIR"), "/atlas_modules.rs"));

/// Resolve a request path to an embedded asset, or `None` for anything not on the
/// allow-list.
///
/// The allow-list is the fixed names plus the modules atlas.list names — there
/// is no directory mapping, so an arbitrary path cannot traverse the filesystem. Query suffixes (e.g. "/app.css?v=25") are
/// stripped before matching so the dashboard's cache-busting query strings resolve.
pub fn asset_for(path: &str) -> Option<Asset> {
    let path = path.split('?').next().unwrap_or(path);
    match path {
        "/" | "/index.html" => Some(Asset {
            body: INDEX_HTML.to_string(),
            content_type: "text/html; charset=utf-8",
        }),
        "/app.css" => Some(Asset {
            body: APP_CSS.to_string(),
            content_type: "text/css; charset=utf-8",
        }),
        "/app.js" => Some(Asset {
            body: APP_JS.to_string(),
            content_type: "text/javascript; charset=utf-8",
        }),
        "/three.min.js" => Some(Asset {
            body: THREE_JS.to_string(),
            content_type: "text/javascript; charset=utf-8",
        }),
        "/OrbitControls.js" => Some(Asset {
            body: ORBIT_CONTROLS_JS.to_string(),
            content_type: "text/javascript; charset=utf-8",
        }),
        _ => ATLAS_MODULES.iter().find(|(route, _)| *route == path).map(|(_, text)| Asset {
            body: text.to_string(),
            content_type: "text/javascript; charset=utf-8",
        }),
    }
}
