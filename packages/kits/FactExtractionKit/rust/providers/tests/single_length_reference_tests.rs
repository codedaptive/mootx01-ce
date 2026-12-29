// codechi:test zut
use crate::single_length_reference::parse;

#[test]
fn single_length_reference_reads_label_texts_null_absent_or_listed() {
    let span = r#"{"row_id":"r1","span_index":0,"text":"t","input_ids":[1,2],"probabilities":[0.5]}"#;
    let rows: [(&str, String, Vec<&str>); 3] = [
        (
            "label_texts null",
            format!(r#"{{"labels":["a","b"],"label_texts":null,"temperature":1.0,"length":8,"spans":[{span}]}}"#),
            vec![],
        ),
        (
            "label_texts absent",
            format!(r#"{{"labels":["a","b"],"temperature":1.0,"length":8,"spans":[{span}]}}"#),
            vec![],
        ),
        (
            "label_texts listed",
            format!(
                r#"{{"labels":["a","b"],"label_texts":["a text","b text"],"temperature":1.0,"length":8,"spans":[{span}]}}"#
            ),
            vec!["a text", "b text"],
        ),
    ];
    for (case, json, expected_texts) in rows {
        let reference = parse(json.as_bytes()).unwrap_or_else(|error| panic!("{case}: {error}"));
        assert_eq!(reference.labels, ["a", "b"], "{case}");
        assert_eq!(reference.label_texts, expected_texts, "{case}");
    }
}
