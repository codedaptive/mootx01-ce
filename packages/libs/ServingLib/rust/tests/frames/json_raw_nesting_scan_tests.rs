// codechi:test zit
use serving_lib::{JSONParseError, JSONRawNestingScan, JSONValueError, JsonValue};

use super::support::nested;

enum Expect {
    Accepted,
    Refused(JSONValueError),
}

fn utf16(text: &str, big_endian: bool) -> Vec<u8> {
    text.encode_utf16().flat_map(|u| if big_endian { u.to_be_bytes() } else { u.to_le_bytes() }).collect()
}

fn utf32_be(text: &str) -> Vec<u8> {
    text.chars().flat_map(|c| u32::from(c).to_be_bytes()).collect()
}

#[test]
fn parse_refuses_nesting_past_127_over_the_raw_text() {
    let deep = JSONValueError::NestingTooDeep { deepest_accepted: 127 };
    let refused_deep = || Expect::Refused(deep.clone());
    let not_utf8 = || Expect::Refused(JSONValueError::NotUtf8);
    let bom = |rest: &str| [&[0xEF, 0xBB, 0xBF][..], rest.as_bytes()].concat();
    let key_deep_first = |n: usize| format!("{{\"a\":{},\"a\":1}}", nested("[", "]", n));
    let key_deep_second = |n: usize| format!("{{\"a\":1,\"a\":{}}}", nested("[", "]", n));
    let rows: Vec<(&str, Vec<u8>, Expect)> = vec![
        ("bracketsInsideAStringAreAccepted",
         format!("{{\"a\":\"{}{}\",\"a\":1}}", "[".repeat(200), "{".repeat(200)).into_bytes(), Expect::Accepted),
        ("escapedQuoteKeepsBracketsInsideTheString",
         format!("{{\"a\":\"\\\"{}\",\"a\":1}}", "[".repeat(200)).into_bytes(), Expect::Accepted),
        ("repeatedKeyWith127ContainersIsAccepted", key_deep_first(126).into_bytes(), Expect::Accepted),
        ("repeatedKeyWith127ContainersDeepSecondIsAccepted", key_deep_second(126).into_bytes(), Expect::Accepted),
        ("wideShallowArrayIsAccepted",
         format!("{{\"a\":[{}],\"a\":1}}", vec!["[]"; 200].join(",")).into_bytes(), Expect::Accepted),
        ("escapedBackslashEndsEscapeBeforeDeepValue",
         format!("{{\"k\":\"\\\\\",\"k\":{}}}", nested("[", "]", 127)).into_bytes(), refused_deep()),
        ("utf8BOMWith127ContainersIsRefusedAsNotUTF8", bom(&key_deep_first(126)), not_utf8()),
        ("utf8BOMWith128ContainersIsRefusedAsNotUTF8", bom(&key_deep_second(127)), not_utf8()),
        ("utf16LEBOMWith128ContainersIsRefusedAsNotUTF8",
         [vec![0xFF, 0xFE], utf16(&key_deep_second(127), false)].concat(), not_utf8()),
        ("utf16BEBOMWith128ContainersIsRefusedAsNotUTF8",
         [vec![0xFE, 0xFF], utf16(&key_deep_second(127), true)].concat(), not_utf8()),
        ("utf32BEWith128ContainersIsRefusedAsNotUTF8", utf32_be(&key_deep_second(127)), not_utf8()),
        ("127NestedArraysAreAccepted", nested("[", "]", 127).into_bytes(), Expect::Accepted),
        ("126ObjectsAroundAnArrayAreAccepted", nested("{\"a\":", "}", 126).replacen("}", "[]}", 1).into_bytes(), Expect::Accepted),
        ("128NestedArraysAreRefused", nested("[", "]", 128).into_bytes(), refused_deep()),
        ("128MixedContainersAreRefused", nested("{\"a\":[", "]}", 64).into_bytes(), refused_deep()),
        ("repeatedKeyWith128ContainersDeepFirstIsRefused", key_deep_first(127).into_bytes(), refused_deep()),
        ("500kOpenBracketsAreRefused", vec![b'['; 500_000], refused_deep()),
        ("balanced500kNestingIsRefused", nested("[", "]", 500_000).into_bytes(), refused_deep()),
    ];
    for (name, body, expected) in rows {
        let parsed = JsonValue::parse(&body);
        match expected {
            Expect::Accepted => {
                assert!(matches!(parsed, Ok(JsonValue::Object(_) | JsonValue::Array(_))), "{name}: {parsed:?}");
                assert_eq!(JSONRawNestingScan::require_accepted_nesting(&body), Ok(()), "{name}");
            }
            Expect::Refused(error) => assert_eq!(parsed, Err(JSONParseError::Value(error)), "{name}"),
        }
    }
}
