// codechi:test zit
use crate::serial::global_lock;

use super::support::estate_tags_of;

/// Keystones tags its VizGraph centrality row with the estate id as uppercase
/// hyphenated text, the form Swift's `uuidString` gives. Rust twin of the
/// Swift `keystonesVizGraphEstateTagIsUppercase`.
#[test]
fn keystones_viz_graph_estate_tag_is_uppercase() {
    let _guard = global_lock();
    let (expected, tags) = estate_tags_of(
        |coord, h| {
            cognition_kit::run_keystones(coord, h, "study", 3, 0.0).expect("keystones");
        },
        "centrality.score",
    );
    assert!(!tags.is_empty(), "keystones must emit a centrality.score row");
    for tag in &tags {
        assert_eq!(tag, &expected, "estate tag must be the uppercase UUID");
    }
}

/// Constellation tags its VizGraph community row with the estate id as
/// uppercase hyphenated text, the form Swift's `uuidString` gives. Rust twin
/// of the Swift `constellationVizGraphEstateTagIsUppercase`.
#[test]
fn constellation_viz_graph_estate_tag_is_uppercase() {
    let _guard = global_lock();
    let (expected, tags) = estate_tags_of(
        |coord, h| {
            cognition_kit::run_constellation(coord, h, "study", 0.0).expect("constellation");
        },
        "community.assignment",
    );
    assert!(!tags.is_empty(), "constellation must emit a community.assignment row");
    for tag in &tags {
        assert_eq!(tag, &expected, "estate tag must be the uppercase UUID");
    }
}
