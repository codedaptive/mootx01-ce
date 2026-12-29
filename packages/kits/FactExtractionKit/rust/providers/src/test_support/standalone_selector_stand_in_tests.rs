// codechi:test rit
use super::*;

const SOURCE: &str = "Alice was born in 1990 in Lyon. She moved to Toronto in 2015.";
const VOCAB: &str = "[PAD]\n[UNK]\n[CLS]\n[SEP]\nalice\nwas\nborn\nin\n1990\nlyon\nshe\nmoved\nto\ntoronto\n2015\n.\nhi\nhel\n##lo\n";

fn vocab() -> tempfile::NamedTempFile {
    let file = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(file.path(), VOCAB).unwrap();
    file
}

fn finding(template: &str, variant: Option<&str>, confidence: f64) -> FactTemplateFinding {
    FactTemplateFinding { template: template.into(), variant: variant.map(String::from), confidence }
}

fn span(start_scalar: usize, end_scalar: usize, text: &str) -> FactTemplateSourceSpan {
    FactTemplateSourceSpan { text: text.into(), start_scalar, end_scalar }
}

fn scores(pairs: &[(&str, f64)]) -> BTreeMap<String, f64> {
    pairs.iter().map(|(name, p)| (name.to_string(), *p)).collect()
}

#[test]
fn standalone_selector_stand_in_findings_follow_the_manifest_policy() {
    let file = vocab();
    type Row<'a> = (&'a str, Option<f64>, Option<usize>, BTreeMap<String, f64>, BTreeMap<String, BTreeMap<String, f64>>, Result<Vec<FactTemplateFinding>, FactExtractionError>);
    let rows: Vec<Row> = vec![
        ("default threshold keeps 0.5, drops 0.49", None, None,
            scores(&[("age", 0.5), ("birthday", 0.49)]), BTreeMap::new(),
            Ok(vec![finding("age", None, 0.5)])),
        ("threshold 0.7 and top_k 1 keep the highest", Some(0.7), Some(1),
            scores(&[("age", 0.8), ("birthday", 0.9), ("city", 0.6)]), BTreeMap::new(),
            Ok(vec![finding("birthday", None, 0.9)])),
        ("variant head: one entry per variant at or above threshold", None, None,
            scores(&[("birthday", 0.8)]),
            BTreeMap::from([("birthday".to_string(), scores(&[("day", 0.6), ("month", 0.4), ("year", 0.5)]))]),
            Ok(vec![finding("birthday", Some("day"), 0.8), finding("birthday", Some("year"), 0.8)])),
        ("higher probability first regardless of name", None, None,
            scores(&[("age", 0.6), ("zodiac", 0.9)]), BTreeMap::new(),
            Ok(vec![finding("zodiac", None, 0.9), finding("age", None, 0.6)])),
        ("probability above one is refused", None, None,
            scores(&[("age", 1.5)]), BTreeMap::new(),
            Err(FactExtractionError::InvalidRequest("selector category contract mismatch".into()))),
    ];
    for (case, threshold, top_k, categories, variants, expected) in rows {
        let stand_in = StandaloneSelectorStandIn::new(file.path(), threshold, top_k).unwrap();
        assert_eq!(stand_in.findings(&categories, &variants), expected, "{case}");
    }
}

#[test]
fn standalone_selector_stand_in_checks_the_source_window() {
    let file = vocab();
    let stand_in = StandaloneSelectorStandIn::new(file.path(), None, None).unwrap();
    let refused = || Err(FactExtractionError::InvalidRequest("selector source exceeds 512 tokens".into()));
    let rows: [(&str, usize, Result<(), FactExtractionError>); 3] = [
        ("hi", 510, Ok(())),
        ("hi", 511, refused()),
        ("hello", 510, refused()),
    ];
    for (word, count, expected) in rows {
        assert_eq!(stand_in.check_source_window(&vec![word; count].join(" ")), expected, "{count} x {word}");
    }
}

#[test]
fn standalone_selector_stand_in_new_refuses_the_policy_the_selector_refuses() {
    let file = vocab();
    let refused = Some("selector threshold or top_k out of range".to_string());
    let rows: [(&str, Option<f64>, Option<usize>, Option<String>); 6] = [
        ("threshold 0.0", Some(0.0), None, refused.clone()),
        ("threshold 1.0", Some(1.0), None, refused.clone()),
        ("threshold NaN", Some(f64::NAN), None, refused.clone()),
        ("top_k 0", None, Some(0), refused.clone()),
        ("no policy", None, None, None),
        ("threshold 0.5 and top_k 3", Some(0.5), Some(3), None),
    ];
    for (case, threshold, top_k, expected) in rows {
        assert_eq!(StandaloneSelectorStandIn::new(file.path(), threshold, top_k).err(), expected, "{case}");
    }
}

#[test]
fn standalone_selector_stand_in_splits_by_content_tokens() {
    let file = vocab();
    let stand_in = StandaloneSelectorStandIn::new(file.path(), None, None).unwrap();
    let invalid = || Err(FactExtractionError::InvalidRequest("invalid selector token budget".into()));
    let rows: [(usize, Result<Vec<FactTemplateSourceSpan>, FactExtractionError>); 4] = [
        (0, invalid()),
        (2047, invalid()),
        (100, Ok(vec![span(0, 61, SOURCE)])),
        (8, Ok(vec![span(0, 31, "Alice was born in 1990 in Lyon."), span(31, 61, " She moved to Toronto in 2015.")])),
    ];
    for (budget, expected) in rows {
        assert_eq!(stand_in.split(SOURCE, budget), expected, "budget {budget}");
    }
}
