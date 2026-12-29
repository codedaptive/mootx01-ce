use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;
use locus_kit::adjectives::{AdjectiveSensitivity, Trust};
use locus_kit::drawer::Drawer;
use locus_kit::drawer_operational::{CaptureChannel, ContentKind};
use locus_kit::filter::RecallFrame;
use substrate_ml::formal_concept_analysis::{BoundedConceptMiner, FormalAttribute, FormalContext};

use crate::capability::{shipped_capabilities, verify_capabilities, NeuronKitCapability};
use crate::error::{RecipeRunError, SubstrateError};

use super::FormalConceptsReceipt;

/// Run the bounded recipe and keep the engine-native context and concepts.
/// Performs the same capability gate and one estate recall as
/// `run_formal_concepts`.
pub fn run_formal_concepts_receipt(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    frame: RecallFrame,
    miner: BoundedConceptMiner,
    now: i64,
) -> Result<FormalConceptsReceipt, RecipeRunError> {
    // B-5: verify capability before any estate touch.
    verify_capabilities(
        &[NeuronKitCapability::FormalConceptAnalysis],
        &shipped_capabilities(),
    )
    .map_err(|e| SubstrateError::new("capability_gate", format!("{e:?}")))?;

    let drawers = coord
        .recall(handle, frame, now)
        .map_err(|e| SubstrateError::new("recall", format!("{e:?}")))?;
    let drawer_ids = drawers.iter().map(|drawer| drawer.id.clone()).collect();

    let rows: Vec<Vec<FormalAttribute>> =
        drawers.iter().map(formal_attributes_for_drawer).collect();
    let context = FormalContext::new(&rows);

    let raw_concepts = miner.mine(&context);

    Ok(FormalConceptsReceipt {
        raw_concepts,
        context,
        drawer_ids,
    })
}

/// Build the `FormalAttribute` set for one recalled drawer: the discovery
/// spine (trust, lattice, sensitivity) plus the filing facets as tiebreakers.
///
/// Namespace "locus". Values are the facet enum's Swift case name in lowercase
/// camelCase, not the Rust Debug name (identical in both ports; facet set in
/// SPEC § 4.3). The lattice
/// anchors (udc/qid) are omitted when absent (see the anchor-omission note in
/// the `formal_concepts_recipe` module docs).
pub(super) fn formal_attributes_for_drawer(drawer: &Drawer) -> Vec<FormalAttribute> {
    let mut attributes = vec![
        // Spine — provenance: how the substrate qualifies the row's reliability.
        FormalAttribute::new("locus", "trust", trust_value(drawer.trust())),
        // Spine — access posture.
        FormalAttribute::new(
            "locus",
            "sensitivity",
            sensitivity_value(drawer.adjective_sensitivity()),
        ),
        // Tiebreakers: filing facets, which refine a concept without defining it.
        FormalAttribute::new("locus", "kind", content_kind_value(drawer.content_kind())),
        FormalAttribute::new(
            "locus",
            "channel",
            capture_channel_value(drawer.capture_channel()),
        ),
        FormalAttribute::new("locus", "room", &drawer.parent_node_id),
    ];
    // Spine: about-ness, the lattice anchors locating the drawer in knowledge
    // space. Omit-on-absent is load-bearing. An unanchored drawer contributes
    // no udc or qid attribute, so unanchored drawers never fuse through a
    // shared empty anchor. "" marks no udc_code. None marks no wikidata_qid,
    // and an empty qid string counts as absent too.
    if !drawer.udc_code.is_empty() {
        attributes.push(FormalAttribute::new("locus", "udc", &drawer.udc_code));
    }
    if let Some(qid) = &drawer.wikidata_qid {
        if !qid.is_empty() {
            attributes.push(FormalAttribute::new("locus", "qid", qid));
        }
    }
    attributes
}

fn trust_value(trust: Trust) -> &'static str {
    match trust {
        Trust::Verbatim => "verbatim",
        Trust::Observed => "observed",
        Trust::Imported => "imported",
        Trust::Canonical => "canonical",
        Trust::Derived => "derived",
        Trust::Proposed => "proposed",
        Trust::Ambient => "ambient",
    }
}

fn content_kind_value(kind: ContentKind) -> &'static str {
    match kind {
        ContentKind::Prose => "prose",
        ContentKind::Code => "code",
        ContentKind::Transcript => "transcript",
        ContentKind::List => "list",
        ContentKind::StructuredJson => "structuredJSON",
        ContentKind::ImageCaption => "imageCaption",
        ContentKind::FingerprintOnly => "fingerprintOnly",
        ContentKind::Dataset => "dataset",
    }
}

fn capture_channel_value(channel: CaptureChannel) -> &'static str {
    match channel {
        CaptureChannel::Typed => "typed",
        CaptureChannel::Voiced => "voiced",
        CaptureChannel::Ocr => "ocr",
        CaptureChannel::ImportedFile => "importedFile",
        CaptureChannel::Sensor => "sensor",
        CaptureChannel::Actuator => "actuator",
    }
}

fn sensitivity_value(sensitivity: AdjectiveSensitivity) -> &'static str {
    match sensitivity {
        AdjectiveSensitivity::Normal => "normal",
        AdjectiveSensitivity::Elevated => "elevated",
        AdjectiveSensitivity::Restricted => "restricted",
        AdjectiveSensitivity::Secret => "secret",
    }
}
