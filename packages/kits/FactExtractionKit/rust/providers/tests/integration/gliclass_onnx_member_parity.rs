use crate::parity_decision::ParityDecision;
use crate::receipt_parity::ReceiptParity;
use crate::single_length_reference::load_reference;
use fact_extraction_kit_providers::gliclass_member::rewrite_source;
use fact_extraction_kit_providers::gliclass_runtime::{load_prompt_tokenizer, prompt_ids};
use fact_extraction_kit_providers::{load_onnx_gliclass_member, GliclassMemberManifest};
use model_runtime_kit::{now_millis, ClassificationRequest, ModelRuntimeBackend, RuntimeLabel};
use std::sync::atomic::AtomicBool;
use uuid::Uuid;

#[test]
fn onnx_gliclass_finder_members_load_past_the_input_check() {
    let Some(paths) = std::env::var_os("MOOT_GLICLASS_ONNX_LOAD_MEMBERS").filter(|value| !value.is_empty()) else {
        println!("skip gliclass-onnx-load: MOOT_GLICLASS_ONNX_LOAD_MEMBERS is unset or empty");
        return;
    };
    for directory in std::env::split_paths(&paths) {
        let mut backend = load_onnx_gliclass_member(&directory)
            .unwrap_or_else(|error| panic!("{}: {error:?}", directory.display()));
        backend.unload();
    }
}

#[test]
fn onnx_gliclass_finder_members_match_their_own_reference() {
    let Some(paths) = std::env::var_os("MOOT_GLICLASS_ONNX_MEMBERS").filter(|value| !value.is_empty()) else {
        println!("skip gliclass-onnx-parity: MOOT_GLICLASS_ONNX_MEMBERS is unset or empty");
        return;
    };
    let mut count_mismatches = Vec::new();
    let mut id_mismatches = Vec::new();
    let mut over_tolerance = Vec::new();
    for directory in std::env::split_paths(&paths) {
        let (reference, expected_count) = load_reference(&directory);
        let manifest = GliclassMemberManifest::load(&directory, "gliclass-onnx").expect("valid member manifest");
        assert_eq!(manifest.labels, reference.labels, "{}: labels", directory.display());
        assert_eq!(manifest.temperature, reference.temperature, "{}: temperature", directory.display());
        assert_eq!(reference.label_texts.len(), reference.labels.len(), "{}: label texts", directory.display());
        let tokenizer = load_prompt_tokenizer(&directory.join("tokenizer.json")).expect("prompt tokenizer");
        let mut backend = load_onnx_gliclass_member(&directory).expect("ONNX GLiClass member loads");
        let labels: Vec<RuntimeLabel> = reference.labels.iter().zip(&reference.label_texts)
            .map(|(id, text)| RuntimeLabel { id: id.clone(), text: text.clone() }).collect();
        let (mut worst, mut worst_span, mut worst_label) = (0.0_f64, String::new(), String::new());
        let (mut scored, ids_before, mut member_over) = (0, id_mismatches.len(), Vec::new());
        for span in &reference.spans {
            let name = format!("{}#{}", span.row_id, span.span_index);
            let text = rewrite_source(&span.text);
            let ids = prompt_ids(&tokenizer, &reference.label_texts, &text).expect("span input ids").0;
            if ids != span.input_ids {
                id_mismatches.push(format!("{} {name}: product {ids:?}, reference {:?}", directory.display(), span.input_ids));
            }
            let request = ClassificationRequest {
                request_id: Uuid::new_v4(), text, labels: labels.clone(), multi_label: true,
                task_recipe: String::new(), limit: labels.len(), deadline_millis: now_millis() + 600_000,
            };
            let result = backend.classify(&request, &AtomicBool::new(false)).expect("span classification");
            assert_eq!(span.probabilities.len(), labels.len(), "{name}: reference probability count");
            assert_eq!(result.scores.len(), labels.len(), "{name}: score count");
            for ((label, expected), score) in labels.iter().zip(&span.probabilities).zip(&result.scores) {
                assert_eq!(score.label_id, label.id, "{name}: score label order");
                let difference = (score.value - expected).abs();
                assert!(score.value.is_finite() && difference.is_finite(), "{name}/{}: product {}, reference {expected}", label.id, score.value);
                if difference > worst {
                    (worst, worst_span, worst_label) = (difference, name.clone(), label.id.clone());
                }
                if difference > 0.01 {
                    member_over.push(format!("{} {name}/{}: product {}, reference {expected}, abs_diff {difference}", directory.display(), label.id, score.value));
                }
            }
            scored += 1;
        }
        let receipt = ReceiptParity::read_member(&directory, 0.01);
        let decision = ParityDecision::of(receipt.within_bar, worst, 0.01);
        println!(
            "gliclass-onnx-parity {} length={} spans={scored} expected={expected_count} labels={} max_abs_diff={worst} worst_span={worst_span} worst_label={worst_label} id_mismatches={} over_tolerance={} within_bar={} own_reference_max_abs={} parity={decision:?}",
            directory.file_name().expect("member folder name").to_string_lossy(), reference.length,
            reference.labels.len(), id_mismatches.len() - ids_before, member_over.len(),
            receipt.within_bar.map_or("absent".to_owned(), |within| within.to_string()),
            receipt.own_max_abs.map_or("absent".to_owned(), |max_abs| max_abs.to_string()),
        );
        for line in &member_over {
            println!("gliclass-onnx-parity over_tolerance {line}");
        }
        if decision == ParityDecision::OverBar {
            over_tolerance.extend(member_over);
        }
        if scored != expected_count {
            count_mismatches.push(format!("{}: scored {scored}, expected {expected_count}", directory.display()));
        }
        backend.unload();
    }
    assert!(count_mismatches.is_empty(), "{count_mismatches:#?}");
    assert!(id_mismatches.is_empty(), "{id_mismatches:#?}");
    assert!(over_tolerance.is_empty(), "{over_tolerance:#?}");
}
