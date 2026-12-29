// codechi:test zut
use super::*;
use crate::arctic_selector::tests::template_folder;

const AGE: &str = r#"{"categories":{"labels":["age"],"kind":"multilabel"}}"#;
const OK: Result<(), &str> = Ok(());
const UNSUPPORTED: Result<(), &str> = Err("unsupported Arctic selector package manifest");
const DIGEST: Result<(), &str> = Err("selector template digest mismatch");
const POLICY: Result<(), &str> = Err("selector threshold or top_k out of range");
const ROUTING: Result<(), &str> = Err("routing heads must be multilabel");

#[test]
fn check_standalone_selector_refuses_each_invalid_header_in_order() {
    let (dir, digest) = template_folder();
    let zeros = "0".repeat(64);
    let g64 = "g".repeat(64);
    let rows: [(&str, &str, &str, &str, &str, &str, &str, Result<(), &str>); 17] = [
        ("valid", "1", "arctic-cls-multihead-v1", &digest, AGE, "", &digest, OK),
        ("schema 2", "2", "arctic-cls-multihead-v1", &digest, AGE, "", &digest, UNSUPPORTED),
        ("other architecture", "1", "arctic-cls-v2", &digest, AGE, "", &digest, UNSUPPORTED),
        ("short expected digest", "1", "arctic-cls-multihead-v1", "abc", AGE, "", "abc", DIGEST),
        ("non-hex expected digest", "1", "arctic-cls-multihead-v1", &g64, AGE, "", &g64, DIGEST),
        ("manifest digest differs", "1", "arctic-cls-multihead-v1", &digest, AGE, "", &zeros, DIGEST),
        ("template bytes differ", "1", "arctic-cls-multihead-v1", &zeros, AGE, "", &zeros,
            Err("selector package template bytes mismatch")),
        ("threshold 1.5", "1", "arctic-cls-multihead-v1", &digest, AGE, r#","threshold":1.5"#, &digest, POLICY),
        ("top_k 0", "1", "arctic-cls-multihead-v1", &digest, AGE, r#","top_k":0"#, &digest, POLICY),
        ("no categories head", "1", "arctic-cls-multihead-v1", &digest,
            r#"{"other":{"labels":["age"],"kind":"multilabel"}}"#, "", &digest, Err("selector missing category head")),
        ("no labels", "1", "arctic-cls-multihead-v1", &digest,
            r#"{"categories":{"labels":[],"kind":"multilabel"}}"#, "", &digest, Err("invalid selector head categories")),
        ("empty label", "1", "arctic-cls-multihead-v1", &digest,
            r#"{"categories":{"labels":[""],"kind":"multilabel"}}"#, "", &digest, Err("invalid selector head categories")),
        ("duplicate label", "1", "arctic-cls-multihead-v1", &digest,
            r#"{"categories":{"labels":["age","age"],"kind":"multilabel"}}"#, "", &digest,
            Err("invalid selector head categories")),
        ("unknown kind", "1", "arctic-cls-multihead-v1", &digest,
            r#"{"categories":{"labels":["age"],"kind":"softmax"}}"#, "", &digest, Err("invalid selector head categories")),
        ("categorical categories", "1", "arctic-cls-multihead-v1", &digest,
            r#"{"categories":{"labels":["age"],"kind":"categorical"}}"#, "", &digest, ROUTING),
        ("categorical variant head", "1", "arctic-cls-multihead-v1", &digest,
            r#"{"categories":{"labels":["age"],"kind":"multilabel"},"variant__age":{"labels":["a","b"],"kind":"categorical"}}"#,
            "", &digest, ROUTING),
        ("categorical non-routing head", "1", "arctic-cls-multihead-v1", &digest,
            r#"{"categories":{"labels":["age"],"kind":"multilabel"},"polarity":{"labels":["a","b"],"kind":"categorical"}}"#,
            "", &digest, OK),
    ];
    for (case, schema, architecture, manifest_digest, heads, policy, expected_digest, expected) in rows {
        let header: StandaloneHeader = serde_json::from_str(&format!(
            r#"{{"schema_version":{schema},"architecture":"{architecture}","template_sha256":"{manifest_digest}","heads":{heads}{policy}}}"#
        ))
        .unwrap();
        let got = check_standalone_selector(dir.path(), expected_digest, &header);
        assert_eq!(got, expected.map_err(String::from), "{case}");
    }
}
