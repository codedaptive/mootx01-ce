use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::{EstateCoordinator, MatrixCalibrationCurve};
use locus_kit::filter::RecallFrame;
use locus_kit::provenance::SourceType;
use neuron_kit::{calibrate, synthesize, DrawerRow, DrawerRowMeta, RecallPage};

use crate::capability::{shipped_capabilities, verify_capabilities, NeuronKitCapability};
use crate::error::{RecipeRunError, SubstrateError};

use super::TrustGroundedOutput;

/// Authority score for a source type (higher = more trustworthy). Canonical and
/// User outrank derived and inferred provenance. The weights are a recipe-level
/// choice, not a substrate constant.
fn trust_rank(st: SourceType) -> i32 {
    match st {
        SourceType::Canonical => 5,
        SourceType::User => 4,
        SourceType::Imported => 3,
        SourceType::Observed => 2,
        SourceType::Derived => 1,
        _ => 0,
    }
}

/// `true` for the high-trust tier (Canonical or User).
fn is_high_trust(st: SourceType) -> bool {
    trust_rank(st) >= 4
}

/// Recall via `frame`, rank by provenance trust, and synthesize the trust-ordered
/// set. Read-only; a recall failure propagates as `RecipeRunError::Substrate`.
///
/// `calibration_curve`: `Some(&curve)` attaches calibrated confidences to the
/// output. `None` skips calibration.
pub fn run_trust_grounded_synthesis(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    mut frame: RecallFrame,
    calibration_curve: Option<&MatrixCalibrationCurve>,
    now: i64,
    node_names: &std::collections::HashMap<String, (String, String)>,
) -> Result<TrustGroundedOutput, RecipeRunError> {
    // B-5: capability gate before any substrate touch.
    verify_capabilities(&[NeuronKitCapability::Synthesize], &shipped_capabilities())?;

    // Force .full hydration: synthesize reads drawer bodies. Per LOCUSKIT_SPEC § 5
    // B-12 (.structured) and B-6 (.bitmap_only), those modes return content == "",
    // which yields an empty context document. The caller does not choose this.
    // Other frame fields are kept.
    frame.hydration_level = locus_kit::filter::HydrationLevel::Full;

    let mut drawers = coord
        .recall(handle, frame, now)
        .map_err(|e| SubstrateError::new("recall", format!("{e:?}")))?;

    // Trust order: authority desc, then confidence desc, then id asc.
    drawers.sort_by(|a, b| {
        trust_rank(b.source_type())
            .cmp(&trust_rank(a.source_type()))
            .then(b.confidence().raw_value().cmp(&a.confidence().raw_value()))
            .then(a.id.cmp(&b.id))
    });

    let high_trust_count = drawers
        .iter()
        .filter(|d| is_high_trust(d.source_type()))
        .count();
    let ranked_ids: Vec<String> = drawers.iter().map(|d| d.id.clone()).collect();

    // DrawerRow carries only id and content. Synthesis reads first-line excerpts.
    let rows: Vec<DrawerRow> = drawers
        .iter()
        .map(|d| DrawerRow {
            id: d.id.clone(),
            content: d.content.clone(),
        })
        .collect();
    let meta: Vec<DrawerRowMeta> = drawers
        .iter()
        .map(|d| {
            let (wing, room) = node_names
                .get(&d.parent_node_id)
                .cloned()
                .unwrap_or_default();
            DrawerRowMeta {
                parent_node_id: d.parent_node_id.clone(),
                wing,
                room,
                is_currently_believed: true,
                // Provenance feeds make_key_insights, which decodes it fail
                // closed and admits only Normal and Elevated.
                provenance: d.provenance,
            }
        })
        .collect();

    let page = RecallPage {
        rows,
        page_index: 0,
        is_last: true,
    };
    let context = synthesize(&page, &meta, 3);

    // If a calibration curve was supplied, map each confidence ordinal to [0, 1]
    // (raw_value max 56) and calibrate.
    let calibrated_confidences = calibration_curve.map(|curve| {
        let claimed: Vec<f32> = drawers
            .iter()
            .map(|d| d.confidence().raw_value() as f32 / 56.0)
            .collect();
        calibrate(curve, &claimed)
    });

    Ok(TrustGroundedOutput {
        context,
        ranked_ids,
        high_trust_count,
        calibrated_confidences,
    })
}
