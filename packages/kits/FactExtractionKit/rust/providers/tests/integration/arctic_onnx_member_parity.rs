use crate::parity_decision::ParityDecision;
use crate::receipt_parity::ReceiptParity;
use crate::single_length_reference::load_reference;
use fact_extraction_kit_providers::{ArcticMemberManifest, OnnxArcticMember};

#[test]
fn onnx_arctic_finder_members_match_their_own_reference() {
    let Some(paths) = std::env::var_os("MOOT_ARCTIC_ONNX_MEMBERS").filter(|value| !value.is_empty()) else {
        println!("skip arctic-onnx-parity: MOOT_ARCTIC_ONNX_MEMBERS is unset or empty");
        return;
    };
    let mut count_mismatches = Vec::new();
    let mut id_mismatches = Vec::new();
    let mut over_tolerance = Vec::new();
    for directory in std::env::split_paths(&paths) {
        let (reference, expected_count) = load_reference(&directory);
        let manifest = ArcticMemberManifest::load(&directory).expect("valid member manifest");
        let member = OnnxArcticMember::load(&directory).expect("ONNX Arctic member loads");
        assert_eq!(reference.labels, member.labels(), "{}: labels", directory.display());
        assert_eq!(reference.temperature, manifest.temperature, "{}: temperature", directory.display());
        let (mut worst, mut worst_span, mut worst_label) = (0.0_f64, String::new(), String::new());
        let (mut scored, ids_before, mut member_over) = (0, id_mismatches.len(), Vec::new());
        for span in &reference.spans {
            let name = format!("{}#{}", span.row_id, span.span_index);
            let ids = member.input_ids(&span.text).expect("span input ids");
            if ids != span.input_ids {
                id_mismatches.push(format!("{} {name}: product {ids:?}, reference {:?}", directory.display(), span.input_ids));
            }
            let scores = member.score_heads(&span.text).expect("span scores").remove("categories").expect("categories head");
            assert_eq!(span.probabilities.len(), reference.labels.len(), "{name}: reference probability count");
            assert_eq!(scores.len(), reference.labels.len(), "{name}: score count");
            for (label, expected) in reference.labels.iter().zip(&span.probabilities) {
                let observed = scores[label];
                let difference = (observed - expected).abs();
                assert!(difference.is_finite(), "{name}/{label}: product {observed}, reference {expected}");
                if difference > worst {
                    (worst, worst_span, worst_label) = (difference, name.clone(), label.clone());
                }
                if difference > 0.01 {
                    member_over.push(format!("{} {name}/{label}: product {observed}, reference {expected}, abs_diff {difference}", directory.display()));
                }
            }
            scored += 1;
        }
        let receipt = ReceiptParity::read(&directory);
        let decision = ParityDecision::of(receipt.within_bar, worst, 0.01);
        println!(
            "arctic-onnx-parity {} length={} spans={scored} expected={expected_count} labels={} max_abs_diff={worst} worst_span={worst_span} worst_label={worst_label} id_mismatches={} over_tolerance={} within_bar={} own_reference_max_abs={} parity={decision:?}",
            directory.file_name().expect("member folder name").to_string_lossy(), reference.length,
            reference.labels.len(), id_mismatches.len() - ids_before, member_over.len(),
            receipt.within_bar.map_or("absent".to_owned(), |within| within.to_string()),
            receipt.own_max_abs.map_or("absent".to_owned(), |max_abs| max_abs.to_string()),
        );
        for line in &member_over {
            println!("arctic-onnx-parity over_tolerance {line}");
        }
        if decision == ParityDecision::OverBar {
            over_tolerance.extend(member_over);
        }
        if scored != expected_count {
            count_mismatches.push(format!("{}: scored {scored}, expected {expected_count}", directory.display()));
        }
        let _ = member.unload();
    }
    assert!(count_mismatches.is_empty(), "{count_mismatches:#?}");
    assert!(id_mismatches.is_empty(), "{id_mismatches:#?}");
    assert!(over_tolerance.is_empty(), "{over_tolerance:#?}");
}
