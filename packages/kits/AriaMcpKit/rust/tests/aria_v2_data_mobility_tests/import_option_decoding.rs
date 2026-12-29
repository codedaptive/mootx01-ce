// codechi:test rit
use serving_lib::JsonValue;
use aria_mcp::v2::data_mobility::*;

use super::support::arguments;

// ---------------------------------------------------------------------------
// Mode case-insensitivity: reclassify_fdc and palace_import
// ---------------------------------------------------------------------------

#[test]
fn reclassify_fdc_mode_is_case_insensitive() {
    // "ALL" must decode to All without error; fails if the decoder doesn't
    // call to_lowercase() before the enum match.
    let upper = V2ReclassifyFdcRequest::decode(&arguments([
        ("mode", JsonValue::String("ALL".to_owned())),
    ])).unwrap();
    assert_eq!(upper.mode, V2FdcReclassifyMode::All,
        "uppercase ALL must decode to All; got {:?}", upper.mode);

    let mixed = V2ReclassifyFdcRequest::decode(&arguments([
        ("mode", JsonValue::String("SuspectOnly".to_owned())),
    ])).unwrap();
    assert_eq!(mixed.mode, V2FdcReclassifyMode::SuspectOnly,
        "mixed-case SuspectOnly must decode to SuspectOnly; got {:?}", mixed.mode);
}

#[test]
fn palace_import_mode_is_case_insensitive() {
    // "BACKGROUND" must decode to Background without error; fails if the
    // decoder doesn't call to_lowercase() before the enum match.
    let upper = V2PalaceImportRequest::decode(&arguments([
        ("palace_path", JsonValue::String("/tmp/palace".to_owned())),
        ("mode", JsonValue::String("BACKGROUND".to_owned())),
    ])).unwrap();
    assert_eq!(upper.mode, Some(V2ImportMode::Background),
        "uppercase BACKGROUND must decode to Background; got {:?}", upper.mode);

    let title = V2PalaceImportRequest::decode(&arguments([
        ("palace_path", JsonValue::String("/tmp/palace".to_owned())),
        ("mode", JsonValue::String("Foreground".to_owned())),
    ])).unwrap();
    assert_eq!(title.mode, Some(V2ImportMode::Foreground),
        "title-case Foreground must decode to Foreground; got {:?}", title.mode);
}

// ---------------------------------------------------------------------------
// return_id_map: the decoder accepts the key without rejection
// ---------------------------------------------------------------------------

#[test]
fn json_import_accepts_return_id_map() {
    // return_id_map:true must decode without error; fails if the key is not
    // in the strict_object allow-list, which would produce a V2DecodeError.
    let with_map = V2JsonImportRequest::decode(&arguments([
        ("path", JsonValue::String("/tmp/seed.json".to_owned())),
        ("return_id_map", JsonValue::Bool(true)),
    ])).expect("return_id_map:true must be accepted");
    assert!(with_map.return_id_map, "return_id_map:true must set return_id_map to true");

    let without_map = V2JsonImportRequest::decode(&arguments([
        ("path", JsonValue::String("/tmp/seed.json".to_owned())),
        ("return_id_map", JsonValue::Bool(false)),
    ])).expect("return_id_map:false must be accepted");
    assert!(!without_map.return_id_map, "return_id_map:false must set return_id_map to false");

    let absent = V2JsonImportRequest::decode(&arguments([
        ("path", JsonValue::String("/tmp/seed.json".to_owned())),
    ])).expect("absent return_id_map must default cleanly");
    assert!(!absent.return_id_map, "absent return_id_map must default to false");
}

// ---------------------------------------------------------------------------
// Mode whitespace trim — reclassify_fdc and palace_import
// ---------------------------------------------------------------------------

#[test]
fn reclassify_fdc_mode_trims_whitespace() {
    // "ALL " (trailing space) must decode without error and produce All after
    // trim + lowercase. Fails if the decoder lowercases before trimming —
    // "all " would not match any variant and would error.
    let with_trailing = V2ReclassifyFdcRequest::decode(&arguments([
        ("mode", JsonValue::String("ALL ".to_owned())),
    ])).expect("\"ALL \" with trailing space must be accepted");
    assert_eq!(with_trailing.mode, V2FdcReclassifyMode::All,
        "\"ALL \" must trim and decode to All; got {:?}", with_trailing.mode);

    let with_leading = V2ReclassifyFdcRequest::decode(&arguments([
        ("mode", JsonValue::String(" SuspectOnly".to_owned())),
    ])).expect("\" SuspectOnly\" with leading space must be accepted");
    assert_eq!(with_leading.mode, V2FdcReclassifyMode::SuspectOnly,
        "\" SuspectOnly\" must trim and decode to SuspectOnly; got {:?}", with_leading.mode);
}

#[test]
fn palace_import_mode_trims_whitespace() {
    let with_trailing = V2PalaceImportRequest::decode(&arguments([
        ("palace_path", JsonValue::String("/tmp/palace".to_owned())),
        ("mode", JsonValue::String("BACKGROUND ".to_owned())),
    ])).expect("\"BACKGROUND \" with trailing space must be accepted");
    assert_eq!(with_trailing.mode, Some(V2ImportMode::Background),
        "\"BACKGROUND \" must trim and decode to Background; got {:?}", with_trailing.mode);

    let with_leading = V2PalaceImportRequest::decode(&arguments([
        ("palace_path", JsonValue::String("/tmp/palace".to_owned())),
        ("mode", JsonValue::String(" Foreground".to_owned())),
    ])).expect("\" Foreground\" with leading space must be accepted");
    assert_eq!(with_leading.mode, Some(V2ImportMode::Foreground),
        "\" Foreground\" must trim and decode to Foreground; got {:?}", with_leading.mode);
}
