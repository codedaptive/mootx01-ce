// codechi:test rit
use corpus_kit::encoder::EncoderError;
use corpus_kit_providers::onnx_input_form::OnnxInputForm;
use corpus_kit_providers::onnx_pair_form::OnnxPairForm;
use corpus_kit_providers::onnx_tokenizer::PairTokens;

use super::support::*;

#[test]
fn the_declared_inputs_choose_the_form() {
    let rows: [(&[&str], Option<OnnxInputForm>); 5] = [
        (&["input_ids", "attention_mask"], Some(OnnxInputForm::Ids)),
        (&["input_high", "input_mid", "input_low", "attention_mask"], Some(OnnxInputForm::ThreePlane)),
        (&["input_ids", "token_type_ids", "attention_mask"], Some(OnnxInputForm::Ids)),
        (&["pixel_values"], None),
        (&["input_high", "input_low", "attention_mask"], None),
    ];
    for (declared, expected) in rows {
        let names: Vec<String> = declared.iter().map(|n| n.to_string()).collect();
        let result = OnnxInputForm::from_input_names(&names, "vea-model");
        match (expected, result) {
            (Some(form), Ok(chosen)) => assert_eq!(chosen, form, "{declared:?}"),
            (None, Err(EncoderError::LoadFailed(text))) => {
                assert!(text.contains("vea-model"), "{declared:?}: {text}");
                assert!(declared.iter().all(|n| text.contains(n)), "{declared:?}: {text}");
            }
            (_, other) => panic!("{declared:?}: {other:?}"),
        }
    }
}

#[test]
fn three_plane_inputs_refuse_an_id_out_of_range() {
    let lists = [vec![101u32, 8_388_608, 102]];
    let refs: Vec<&Vec<u32>> = lists.iter().collect();
    let result = OnnxInputForm::ThreePlane.inputs(&refs, shape(1, 32), 0, "vea-model");
    assert!(matches!(result, Err(EncoderError::InferenceFailed(_))), "{:?}", result.err());
}

#[test]
fn the_pair_graph_chooses_its_form() {
    const IDS: &[&str] = &["input_ids", "attention_mask", "token_type_ids"];
    const PLANES: &[&str] = &["input_high", "input_mid", "input_low", "attention_mask", "token_type_ids"];
    let rows: [(&[&str], Option<&[i64]>, Option<OnnxPairForm>); 9] = [
        (IDS, None, Some(OnnxPairForm::Ids)),
        (&["token_type_ids", "attention_mask", "input_ids"], Some(&[1]), Some(OnnxPairForm::Ids)),
        (PLANES, Some(&[1, 2]), Some(OnnxPairForm::ThreePlane { width: 2 })),
        (&["pixel_values"], Some(&[1, 2]), None),
        (&["input_ids", "attention_mask", "token_type_ids", "position_ids"], None, None),
        (&["input_high", "input_mid", "input_low", "attention_mask"], Some(&[1, 2]), None),
        (PLANES, Some(&[1, 0]), None),
        (PLANES, Some(&[1]), None),
        (PLANES, None, None),
    ];
    for (declared, logits, expected) in rows {
        let names: Vec<String> = declared.iter().map(|n| n.to_string()).collect();
        match (expected, OnnxPairForm::from_graph(&names, logits, "pair-model")) {
            (Some(form), Ok(chosen)) => assert_eq!(chosen, form, "{declared:?} {logits:?}"),
            (None, Err(EncoderError::InferenceFailed(text))) => assert!(text.contains("pair-model"), "{declared:?} {logits:?}: {text}"),
            (_, other) => panic!("{declared:?} {logits:?}: {other:?}"),
        }
    }
}

#[test]
fn only_the_three_plane_logits_keep_column_zero() {
    let rows: [(OnnxPairForm, Vec<f32>, usize, Vec<f32>); 2] = [
        (OnnxPairForm::ThreePlane { width: 2 }, vec![8.95, 0.0, -1.5, 3.0], 2, vec![8.95, -1.5]),
        (OnnxPairForm::Ids, vec![0.5, -2.0], 2, vec![0.5, -2.0]),
    ];
    for (form, values, rows, expected) in rows {
        assert_eq!(form.column_zero(values, rows), expected, "{form:?}");
    }
}

#[test]
fn three_plane_pair_inputs_refuse_an_id_out_of_range() {
    let pair = PairTokens { ids: vec![101, 8_388_608, 102], type_ids: vec![0, 0, 0] };
    let result = OnnxPairForm::ThreePlane { width: 2 }.inputs(&[&pair], shape(1, 32), 0, "pair-model");
    assert!(matches!(result, Err(EncoderError::InferenceFailed(_))), "{:?}", result.map(|inputs| inputs.len()));
}
