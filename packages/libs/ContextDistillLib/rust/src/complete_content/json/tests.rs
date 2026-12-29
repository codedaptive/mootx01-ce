// codechi:test zit
//! Unit tests for the complete-content JSON transforms.

use super::blocks::blocks;
use super::declarations::declarations;
use super::fields::fields;
use super::parse::parse;
use super::tables::tables;

#[test]
fn parser_domain_matches_native_swift() {
    assert!(parse(&"9".repeat(4300)).is_some());
    assert!(parse(&"9".repeat(4301)).is_none());
    assert!(parse(&format!("-{}", "9".repeat(4300))).is_some());
    assert!(parse(&format!("{}0{}", "[".repeat(127), "]".repeat(127))).is_some());
    assert!(parse(&format!("{}0{}", "[".repeat(128), "]".repeat(128))).is_none());
}
#[test]
fn every_json_transform_preserves_source_line_terminators() {
    let count = |s: &str| s.len() as u64;
    let rows = (0..45).map(|i|format!("{{\"kind\":\"func\",\"name\":\"function{i}\",\"signature\":\"public func function{i}()\",\"longRepeatedFieldName\":{i}}}")).collect::<Vec<_>>().join(",");
    let json = format!("[{rows}]");
    for separator in [
        "\n", "\r\n", "\r", "\u{b}", "\u{c}", "\u{1c}", "\u{1d}", "\u{1e}", "\u{85}",
        "\u{2028}", "\u{2029}",
    ] {
        let source = format!("{json}{separator}Following prose.");
        let table = tables(&source, &count);
        assert_ne!(table, source);
        assert!(
            table.ends_with(&format!("{separator}Following prose.")),
            "tables {separator:?}"
        );
        let declared = declarations(&table, &count);
        assert!(declared.contains("$swiftDeclarations rows"));
        assert!(
            declared.ends_with(&format!("{separator}Following prose.")),
            "declarations {separator:?}"
        );
        let source=format!("{{\n    \"someKey\":    123,\n    \"anotherKey\":    true\n}}{separator}Following prose.");
        let block = blocks(&source, &count);
        assert_eq!(
            block,
            format!("{{\"someKey\":123,\"anotherKey\":true}}{separator}Following prose."),
            "blocks {separator:?}"
        );
    }
}
#[test]
fn strict_ordered_json() {
    let v = parse("{\"z\":9999999999999999999999999999999999,\"a\":1}").unwrap();
    assert_eq!(
        v.dump(),
        "{\"z\":9999999999999999999999999999999999,\"a\":1}"
    );
    for s in ["{\"a\":1,\"a\":2}", "-0", "1.0", "1e2", "NaN", "01"] {
        assert!(parse(s).is_none(), "{s}");
    }
}
#[test]
fn swift_fields() {
    assert_eq!(fields("public class Foo"), Some(("class", "Foo")));
    assert_eq!(fields("public static func + (a: Int)"), Some(("func", "")));
    assert_eq!(fields("init?(x: Int)"), Some(("init", "")));
    assert_eq!(fields(" let x"), None);
}
