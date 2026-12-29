// codechi:test zut
use super::{LoraRefusal, LoraTensor, LoraTensorFile};

fn file(header: &str, data: &[u8]) -> Vec<u8> {
    let mut bytes = (header.len() as u64).to_le_bytes().to_vec();
    bytes.extend(header.as_bytes());
    bytes.extend(data);
    bytes
}

#[test]
fn tensors_are_read_by_offset_as_little_endian_bits() {
    let bytes = file(r#"{"__metadata__":{"format":"pt"},
        "x":{"dtype":"F16","shape":[1,2],"data_offsets":[2,6]},
        "y":{"dtype":"F16","shape":[1],"data_offsets":[0,2]}}"#, &[0x01, 0x02, 0x00, 0x3C, 0x00, 0xC0]);
    let tensors = LoraTensorFile::from_slice("contact-v1", &bytes).unwrap().tensors;
    assert_eq!(tensors.into_values().collect::<Vec<_>>(), [
        LoraTensor { name: "x".into(), shape: vec![1, 2], bits: vec![0x3C00, 0xC000] },
        LoraTensor { name: "y".into(), shape: vec![1], bits: vec![0x0201] },
    ]);
}

#[test]
fn malformed_tensor_file_is_refused() {
    let object = "header is not a JSON object";
    let entry = "header entry x is malformed";
    let bounds = "data_offsets of x are out of bounds";
    let rows = [
        ("shorter than the length", vec![0u8; 7], "shorter than 8 bytes"),
        ("header past the end", 3u64.to_le_bytes().iter().copied().chain(*b"{}").collect(),
            "header length 3 is out of bounds"),
        ("header over 16 MiB", file(&format!("{{}}{}", " ".repeat((16 << 20) - 1)), &[]),
            "header length 16777217 is out of bounds"),
        ("header not JSON", file("{", &[]), object),
        ("header not an object", file("[]", &[]), object),
        ("no dtype", file(r#"{"x":{"shape":[1],"data_offsets":[0,2]}}"#, &[0, 0]), entry),
        ("no shape", file(r#"{"x":{"dtype":"F16","data_offsets":[0,2]}}"#, &[0, 0]), entry),
        ("no offsets", file(r#"{"x":{"dtype":"F16","shape":[1]}}"#, &[0, 0]), entry),
        ("offsets past the data", file(r#"{"x":{"dtype":"F16","shape":[1],"data_offsets":[1,3]}}"#, &[0, 0]), bounds),
        ("begin after end", file(r#"{"x":{"dtype":"F16","shape":[1],"data_offsets":[2,0]}}"#, &[0, 0]), bounds),
    ];
    for (case, bytes, reason) in rows {
        assert_eq!(LoraTensorFile::from_slice("contact-v1", &bytes),
            Err(LoraRefusal::MalformedTensorFile { adapter: "contact-v1".into(), reason: reason.into() }), "{case}");
    }
}

#[test]
fn tensor_of_another_dtype_or_size_is_refused() {
    let mismatch = LoraRefusal::TensorSizeMismatch { adapter: "contact-v1".into(), tensor: "x".into() };
    let rows = [
        (r#"{"x":{"dtype":"F32","shape":[1],"data_offsets":[0,4]}}"#,
            LoraRefusal::UnsupportedDType { adapter: "contact-v1".into(), tensor: "x".into(), dtype: "F32".into() }),
        (r#"{"x":{"dtype":"F16","shape":[1],"data_offsets":[0,4]}}"#, mismatch.clone()),
        (r#"{"x":{"dtype":"F16","shape":[3],"data_offsets":[0,4]}}"#, mismatch.clone()),
        (r#"{"x":{"dtype":"F16","shape":[4611686018427387904,4],"data_offsets":[0,4]}}"#, mismatch),
    ];
    for (header, expected) in rows {
        assert_eq!(LoraTensorFile::from_slice("contact-v1", &file(header, &[0; 4])), Err(expected), "{header}");
    }
}

#[test]
fn duplicate_header_keys_precede_entry_checks() {
    let bytes = file(r#"{"x":{"shape":[],"shape":[2]}}"#, &[]);
    assert_eq!(LoraTensorFile::from_slice("x1", &bytes), Err(LoraRefusal::MalformedTensorFile {
        adapter: "x1".into(), reason: "key shape appears twice".into(),
    }));
}
