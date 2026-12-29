// codechi:test zit
use super::support::{config, conformance};
use fact_extraction_kit::{
    is_router_id, json_has_duplicate_keys, json_is_well_formed, route_bin, FactExtractionError, FactRouterConfig,
    FactRouterThresholdMode,
};
use std::collections::BTreeMap;

#[test]
fn repeated_keys_ids_and_unknown_templates_are_refused() {
    let dup = |text: &str| json_has_duplicate_keys(text.as_bytes());
    assert!(dup(r#"{"a":1,"a":2}"#));
    assert!(dup(r#"{"a":1,"\u0061":2}"#)); // the same key once unescaped
    assert!(dup(r#"{"x":[{"b":1},{"c":{"d":1,"d":2}}]}"#)); // in a nested object
    assert!(!dup(r#"{"a":{"a":1},"b":["a","a"],"c":"a"}"#)); // other objects, array strings, values
    assert!(!dup(r#"{"e\u0301":1,"\u00e9":2}"#)); // canonically equivalent, distinct bytes
    assert!(is_router_id("fact_gliclass_plain_s42"));
    for id in ["", "Fact", "a-b", "a/b", "..", "é", "a b"] {
        assert!(!is_router_id(id), "{id}");
    }
    let group = &config().groups["fact"];
    for mode in FactRouterThresholdMode::ALL {
        assert_eq!(route_bin("not_a_template", &BTreeMap::new(), group, mode), None);
    }
}

/// Swift: `wellFormedTextIsWhatBothParsersReadAlike`.
#[test]
fn well_formed_text_is_what_both_parsers_read_alike() {
    let limit = fact_extraction_kit::JSON_MAXIMUM_NESTING;
    let nested = format!("{}{}", "[".repeat(limit + 1), "]".repeat(limit + 1));
    let at_limit = format!("{}{}", "[".repeat(limit), "]".repeat(limit));
    let utf16: Vec<u8> = r#"{"a":1}"#.encode_utf16().flat_map(u16::to_le_bytes).collect();
    for bad in [utf16, vec![0xEF, 0xBB, 0xBF, b'{', b'}'], br#"{"a":1,}"#.to_vec(), b"[1,]".to_vec(),
                vec![b'{', 0x01, b'}'], vec![b'{', 0xFF, b'}'], nested.into_bytes(),
                // Grammar a struct decoder skips in an unknown field: the strict parse refuses it.
                br#"{"a":1.}"#.to_vec(), br#"{"a":01}"#.to_vec(), br#"{"a":"\x41"}"#.to_vec(), b"{\"a\"}".to_vec(),
                // Numbers past the bounds both parsers read alike.
                br#"{"a":-1e400}"#.to_vec(), br#"{"a":-1e309}"#.to_vec(), br#"{"a":1e301}"#.to_vec(),
                format!("[{}]", "9".repeat(200)).into_bytes(), b"[1e-1000]".to_vec(),
                format!("[0.{}1]", "0".repeat(150)).into_bytes(), b"[0.123456789012345678]".to_vec(),
                b"[123456789012345678]".to_vec(), b"[0.0000000000000000000000001]".to_vec(),
                // With an exponent: more than 17 digit characters, or an exponent past 4 characters.
                b"[0.000000000000000001e-200]".to_vec(), b"[0.051348459678647693e256]".to_vec(), b"[1e+0300]".to_vec(),
                b"[1e00001]".to_vec(), b"[1.5e-0001]".to_vec(),
                // Zero with an exponent.
                b"[0e1]".to_vec(), b"[0.00e5]".to_vec(), b"[-0e5]".to_vec()] {
        assert!(!json_is_well_formed(&bad), "{:?}", &bad[..bad.len().min(12)]);
    }
    for good in [r#"{"a":",}]","b":[1,2]}"#.to_string(), "{\n\t\"a\": 1\r\n}".to_string(), at_limit,
                 r#"{"a":"\"[,]"}"#.to_string(),
                 r#"[1e-300,-1e280,0.2,0.046124636818171603,12345678901234567,0.0,-0,1E+2,"1e400"]"#.to_string(),
                 r#"[1e0300,1e+001,0.1234567890123456e-5]"#.to_string()] {
        assert!(json_is_well_formed(good.as_bytes()), "{good:.40}");
    }
    // A key whose escape does not decode answers true: its repeats cannot be compared.
    assert!(json_has_duplicate_keys(br#"{"\q":1}"#));
    assert!(!json_has_duplicate_keys(br#"{"a":1,"b":2}"#));
}

/// Swift: `aRouterConfigNotWellFormedIsRefused`.
#[test]
fn a_router_config_not_well_formed_is_refused() {
    let text = String::from_utf8(conformance("kgf_router_config_v2.json")).unwrap();
    let trimmed = text.trim_end().strip_suffix('}').unwrap().to_string();
    let limit = fact_extraction_kit::JSON_MAXIMUM_NESTING;
    for damaged in [format!("\u{FEFF}{text}"), format!("{trimmed},}}"),
                    format!("{trimmed},\"x\":{}{}}}", "[".repeat(limit), "]".repeat(limit))] {
        assert_eq!(FactRouterConfig::parse(damaged.as_bytes(), None).unwrap_err(),
            FactExtractionError::InvalidRequest("invalid finder router".into()));
    }
    assert!(FactRouterConfig::parse(text.as_bytes(), None).is_ok());
}

/// Swift: `aRouterConfigNumberLengthBoundIsTwentyFourDigits`.
#[test]
fn a_router_config_number_length_bound_is_twenty_four_digits() {
    let accepted = "0.00000000000000000000001";
    let refused = "0.000000000000000000000001";
    assert_eq!(accepted.bytes().filter(u8::is_ascii_digit).count(), 24,
        "24 digits accepted: literal digit count");
    assert_eq!(refused.bytes().filter(u8::is_ascii_digit).count(), 25,
        "25 digits refused: literal digit count");
    assert_eq!(accepted.bytes().filter(|b| matches!(b, b'1'..=b'9')).count(), 1,
        "24 digits accepted: exactly one nonzero digit");
    assert_eq!(refused.bytes().filter(|b| matches!(b, b'1'..=b'9')).count(), 1,
        "25 digits refused: exactly one nonzero digit");
    assert!(!accepted.contains(['e', 'E']), "24 digits accepted: no exponent");
    assert!(!refused.contains(['e', 'E']), "25 digits refused: no exponent");

    // One significant digit stays under the 17-digit bound; no exponent notation
    // gives effective exponents -23/-24, inside the +/-300 bound. These otherwise
    // valid JSON numbers on an accepted unknown key isolate the digit-length bound.
    let text = String::from_utf8(conformance("kgf_router_config_v2.json")).unwrap();
    let trimmed = text.trim_end().strip_suffix('}').unwrap();
    let accepted_config = format!("{trimmed},\"x\":{accepted}}}");
    assert!(FactRouterConfig::parse(accepted_config.as_bytes(), None).is_ok(),
        "24 digits accepted: router config parses");
    let refused_config = format!("{trimmed},\"x\":{refused}}}");
    let result = FactRouterConfig::parse(refused_config.as_bytes(), None);
    assert!(result.is_err(), "25 digits refused: router config is rejected");
    assert_eq!(result.unwrap_err(),
        FactExtractionError::InvalidRequest("invalid finder router".into()),
        "25 digits refused: invalid finder router error");
}
