//! Label projection shared by the AssociationRules steps: the per-drawer facet
//! labels, the capped label table, and the packed presence items.

use std::collections::BTreeSet;

use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer::Drawer;
use locus_kit::drawer_operational::{CaptureChannel, ContentKind};

/// Capacity constant: MatrixO requires field < 64 (6-bit field index).
const MAX_FIELD_COUNT: usize = 64;

/// Canonical lowercase camelCase label for a `ContentKind` variant (the Swift case name; SPEC § 4.3).
/// Not the Rust Debug name.
fn content_kind_label(kind: ContentKind) -> &'static str {
    match kind {
        ContentKind::Prose => "kind:prose",
        ContentKind::Code => "kind:code",
        ContentKind::Transcript => "kind:transcript",
        ContentKind::List => "kind:list",
        ContentKind::StructuredJson => "kind:structuredJSON",
        ContentKind::ImageCaption => "kind:imageCaption",
        ContentKind::FingerprintOnly => "kind:fingerprintOnly",
        ContentKind::Dataset => "kind:dataset",
    }
}

/// Canonical lowercase camelCase string for a `CaptureChannel` variant.
fn capture_channel_label(channel: CaptureChannel) -> &'static str {
    match channel {
        CaptureChannel::Typed => "channel:typed",
        CaptureChannel::Voiced => "channel:voiced",
        CaptureChannel::Ocr => "channel:ocr",
        CaptureChannel::ImportedFile => "channel:importedFile",
        CaptureChannel::Sensor => "channel:sensor",
        CaptureChannel::Actuator => "channel:actuator",
    }
}

/// Canonical lowercase camelCase string for an `AdjectiveSensitivity` variant.
fn sensitivity_label(sensitivity: AdjectiveSensitivity) -> &'static str {
    match sensitivity {
        AdjectiveSensitivity::Normal => "sensitivity:normal",
        AdjectiveSensitivity::Elevated => "sensitivity:elevated",
        AdjectiveSensitivity::Restricted => "sensitivity:restricted",
        AdjectiveSensitivity::Secret => "sensitivity:secret",
    }
}

/// The four categorical label strings for a single recalled drawer.
pub(super) fn drawer_labels(drawer: &Drawer) -> Vec<String> {
    vec![
        content_kind_label(drawer.content_kind()).to_string(),
        capture_channel_label(drawer.capture_channel()).to_string(),
        sensitivity_label(drawer.adjective_sensitivity()).to_string(),
        format!("room:{}", drawer.parent_node_id),
    ]
}

/// Build a sorted, deduplicated label array from the recalled drawer set.
/// Returns the label array (up to `MAX_FIELD_COUNT` entries) and whether
/// the distinct-label count exceeded the cap.
pub(super) fn build_label_table(drawers: &[Drawer]) -> (Vec<String>, bool) {
    let mut seen: BTreeSet<String> = BTreeSet::new();
    for drawer in drawers {
        for label in drawer_labels(drawer) {
            seen.insert(label);
        }
    }
    let all: Vec<String> = seen.into_iter().collect(); // BTreeSet is sorted
    let overflow = all.len() > MAX_FIELD_COUNT;
    let capped = if overflow {
        all.into_iter().take(MAX_FIELD_COUNT).collect()
    } else {
        all
    };
    (capped, overflow)
}

/// The `(field, value)` presence items for a drawer under the given label table.
/// Each label present in the drawer contributes one item with `field = index`
/// and `value = 1`. Labels absent from the table (overflow) are silently dropped.
pub(super) fn drawer_field_values(drawer: &Drawer, labels: &[String]) -> Vec<(u8, u8)> {
    let drawer_label_set = drawer_labels(drawer);
    let mut result = Vec::with_capacity(drawer_label_set.len());
    for label in &drawer_label_set {
        if let Some(idx) = labels.iter().position(|l| l == label) {
            result.push((idx as u8, 1u8));
        }
    }
    result
}
