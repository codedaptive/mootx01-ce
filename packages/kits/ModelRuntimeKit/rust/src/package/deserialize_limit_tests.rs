// codechi:test zut
use super::*;

#[test]
fn decode_limit_field() {
    let rows: [(&str, Option<usize>); 14] = [
        ("3", Some(3)),
        ("3.0", Some(3)),
        ("3e0", Some(3)),
        ("-0.0", Some(0)),
        ("3.5", None),
        ("-1", None),
        ("9007199254740992", Some(9007199254740992)),
        ("9007199254740992.0", Some(9007199254740992)),
        ("9007199254740993", None),
        ("9007199254740994.0", None),
        ("9007199254740993.0", None),
        ("4503599627370497.5", None),
        ("9223372036854775807", None),
        ("1e19", None),
    ];
    for field in ["inputLimit", "outputLimit"] {
        for (text, expected) in rows {
            let number = |name: &str| if name == field { text } else { "1" };
            let json = format!(
                r#"{{"packageID":"p","checkpointRevision":"r","assets":[],"tokenizerHash":"","architecture":"arch","precision":"fp16","backendABI":"abi","adapterVersion":"a","supportedTaskKinds":["token-scoring"],"languages":["en"],"inputLimit":{},"outputLimit":{},"installedBytes":1,"estimatedPeakBytes":1}}"#,
                number("inputLimit"),
                number("outputLimit"),
            );
            let decoded = ModelPackageDescriptor::decode_json(json.as_bytes()).ok().map(|descriptor| {
                if field == "inputLimit" { descriptor.input_limit } else { descriptor.output_limit }
            });
            assert_eq!(decoded, expected, "{field} {text}");
        }
    }
}
