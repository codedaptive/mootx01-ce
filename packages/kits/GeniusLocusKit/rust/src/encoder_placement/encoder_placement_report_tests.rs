// codechi:test rit
use corpus_kit::encoder::{ComputePlacement, PlacementUnit};

use super::EncoderPlacementReport;
use crate::encoder_compute_units::EncoderLane;
use crate::encoder_placement::encoder_placement_kind::EncoderPlacementKind;

const ESTATE: [u8; 16] = [
    0x12, 0x34, 0x56, 0x78, 0x9a, 0xbc, 0xde, 0xf0, 0x01, 0x23, 0x45, 0x67, 0x89, 0xab, 0xcd, 0xef,
];

#[test]
fn serve_line_names_the_provider_when_the_seam_reports_one() {
    use EncoderLane::Recall;
    use EncoderPlacementKind::{Cross, Span};
    use PlacementUnit::{Gpu, NeuralEngine};
    let model = || "arctic".to_string();
    let rows = [
        (
            "on target with a provider",
            EncoderPlacementReport::from_placement(Span, Recall, model(), Gpu, Some(ComputePlacement::on(Gpu, "directml"))),
            "mootx01 encoder: estate 12345678-9abc-def0-0123-456789abcdef arctic span recall on gpu/directml",
        ),
        (
            "fallback with a provider",
            EncoderPlacementReport::from_placement(
                Span, Recall, model(), NeuralEngine, Some(ComputePlacement::fallback(Gpu, "directml", "no engine")),
            ),
            "mootx01 encoder: estate 12345678-9abc-def0-0123-456789abcdef arctic span recall on gpu/directml (requested neural-engine) (fallback: no engine)",
        ),
        (
            "no placement report",
            EncoderPlacementReport::from_placement(Span, Recall, model(), NeuralEngine, None),
            "mootx01 encoder: estate 12345678-9abc-def0-0123-456789abcdef arctic span recall on cpu (requested neural-engine)",
        ),
        (
            "not loaded",
            EncoderPlacementReport::not_loaded(Cross, Recall, model(), NeuralEngine, Some("model_unavailable".into())),
            "mootx01 encoder: estate 12345678-9abc-def0-0123-456789abcdef arctic cross recall on not-loaded (requested neural-engine) (fallback: model_unavailable)",
        ),
    ];
    for (case, report, expected) in rows {
        assert_eq!(report.serve_line(&ESTATE), expected, "{case}");
    }
}
