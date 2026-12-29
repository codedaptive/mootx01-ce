// codechi:test zut
use super::*;
use substrate_types::JsonWholeNumberError;

#[test]
fn decode_byte_field() {
    let rows: [(&str, Option<i64>); 16] = [
        ("3", Some(3)),
        ("3.0", Some(3)),
        ("3e0", Some(3)),
        ("-0.0", Some(0)),
        ("3.5", None),
        ("-1", Some(-1)),
        ("9007199254740992", Some(9007199254740992)),
        ("-9007199254740992", Some(-9007199254740992)),
        ("9007199254740992.0", Some(9007199254740992)),
        ("-9007199254740992.0", Some(-9007199254740992)),
        ("9007199254740993", None),
        ("-9007199254740993", None),
        ("9007199254740994.0", None),
        ("9007199254740993.0", None),
        ("4503599627370497.5", None),
        ("9223372036854775808", None),
    ];
    for field in ["installedBytes", "estimatedPeakBytes", "assetBytes"] {
        for (text, expected) in rows {
            let number = |name: &str| if name == field { text } else { "1" };
            let json = format!(
                r#"{{"packageID":"p","checkpointRevision":"r","assets":[{{"name":"n","path":"/m/n","sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","bytes":{}}}],"tokenizerHash":"","architecture":"arch","precision":"fp16","backendABI":"abi","adapterVersion":"a","supportedTaskKinds":["token-scoring"],"languages":["en"],"inputLimit":1,"outputLimit":1,"installedBytes":{},"estimatedPeakBytes":{}}}"#,
                number("assetBytes"),
                number("installedBytes"),
                number("estimatedPeakBytes"),
            );
            let decoded = ModelPackageDescriptor::decode_json(json.as_bytes()).ok().map(|descriptor| match field {
                "installedBytes" => descriptor.installed_bytes,
                "estimatedPeakBytes" => descriptor.estimated_peak_bytes,
                _ => descriptor.assets[0].bytes,
            });
            assert_eq!(decoded, expected, "{field} {text}");
        }
    }
}

#[test]
fn decode_json_judges_every_occurrence() {
    for (members, expected) in [
        (r#""inputLimi\u0074":9007199254740993.0"#, Err(JsonWholeNumberError::OutOfRange)),
        (r#""inputLimit":9007199254740993.0,"inputLimit":8"#, Err(JsonWholeNumberError::OutOfRange)),
        (r#""inputLimi\u0074":8"#, Ok(8)),
    ] {
        let json = descriptor_json("inputLimit", "8", r#"["en"]"#).replace(r#""inputLimit":8"#, members);
        let decoded = ModelPackageDescriptor::decode_json(json.as_bytes()).map(|descriptor| descriptor.input_limit);
        match (decoded, expected) {
            (Err(error), Err(kind)) => assert!(error.to_string().contains(&kind.to_string()), "{members}: {error}"),
            (decoded, expected) => assert_eq!(decoded.ok(), expected.ok(), "{members}"),
        }
    }
}

fn descriptor_json(field: &str, text: &str, languages: &str) -> String {
    let number = |name: &str, default: &str| if name == field { text.to_string() } else { default.to_string() };
    format!(
        r#"{{"packageID":"p","checkpointRevision":"r","assets":[{{"name":"n","path":"/m/n","sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","bytes":{}}}],"tokenizerHash":"","architecture":"arch","precision":"fp16","backendABI":"abi","adapterVersion":"a","supportedTaskKinds":["classify"],"languages":{languages},"inputLimit":{},"outputLimit":{},"installedBytes":{},"estimatedPeakBytes":{}}}"#,
        number("assetBytes", "4"),
        number("inputLimit", "8"),
        number("outputLimit", "7"),
        number("installedBytes", "6"),
        number("estimatedPeakBytes", "5"),
    )
}
