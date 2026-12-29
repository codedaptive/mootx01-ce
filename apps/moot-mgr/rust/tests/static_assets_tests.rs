// codechi:test zit
use moot_mgr::static_assets::asset_for;

#[test]
fn js_served() {
    let asset = asset_for("/app.js").expect("app.js is served");
    assert!(asset.body.contains("/api/server"));
    assert!(asset.body.contains("/api/control/lane/"));
    assert!(asset.body.contains("/api/control/topology/default-view"));
    assert!(!asset.body.replace("/api/control/lane/", "")
        .replace("/api/control/topology/default-view", "").contains("/api/control"));
}

#[test]
fn served_app_js_starts_with_app_js() {
    let asset = asset_for("/app.js").expect("app.js is served");
    assert!(asset.body.starts_with(include_str!("../../Sources/MootManager/DashboardAssets/app.js")));
}

#[test]
fn served_app_js_has_lane_panel_once() {
    let asset = asset_for("/app.js").expect("app.js is served");
    assert_eq!(asset.body.matches("function lanePanel($) {").count(), 1);
}

#[test]
fn served_app_js_has_lane_connection_once() {
    let asset = asset_for("/app.js").expect("app.js is served");
    assert_eq!(
        asset.body.matches("function laneConnection($, replyText) {").count(),
        1
    );
}

#[test]
fn served_app_js_polls_lane_read_without_token() {
    let asset = asset_for("/app.js").expect("app.js is served");
    let signature = "function laneConnection($, replyText) {";
    assert!(asset.body.contains(signature), "laneConnection is served");
    let lane_connection = &asset.body[asset.body.find(signature).unwrap()..];
    assert!(lane_connection.contains("\"/api/lane\""));
    assert!(!lane_connection.contains("Authorization"));
    assert!(!lane_connection.contains("laneToken"));
    assert!(!lane_connection.contains("Bearer"));
    assert!(!lane_connection.contains("/api/control"));
    let headers: Vec<_> = lane_connection.split("headers:").collect();
    assert_eq!(headers.len(), 2);
    let object = headers[1].split_once('{').unwrap().1.split_once('}').unwrap().0;
    let names: Vec<_> = object.split(',').map(|entry| {
        entry.split(':').next().unwrap().trim().trim_matches(['\'', '"'])
    }).collect();
    assert_eq!(names, ["Accept"]);
}

#[test]
fn served_app_js_ends_with_last_module() {
    let asset = asset_for("/app.js").expect("app.js is served");
    assert!(asset.body.ends_with("\n}\n"));
}

#[test]
fn asset_for_serves_only_listed_atlas_modules() {
    let listed = include_str!("../../Sources/MootManager/DashboardAssets/atlas/atlasSquarify.mjs");
    let asset = asset_for("/atlas/atlasSquarify.mjs?v=2").expect("a listed atlas module is served");
    assert_eq!(asset.body, listed);
    assert_eq!(asset.content_type, "text/javascript; charset=utf-8");
    for path in ["/atlas/x.mjs", "/atlas/../app.js", "/semantic-zoom.mjs", "/atlas/", "/atlas.list"] {
        assert!(asset_for(path).is_none(), "{path}");
    }
}
