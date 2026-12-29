use std::path::PathBuf;

pub(in crate::first_party) fn jsonrpc_example_bytes() -> Vec<Vec<u8>> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../Tests/Conformance/first_party_provider_v1_vectors.json");
    let file = std::fs::read(path).expect("provider vectors readable");
    let marker = b"\"jsonrpc_examples\"";
    let start = file
        .windows(marker.len())
        .position(|w| w == marker)
        .expect("jsonrpc_examples key")
        + marker.len();
    let mut examples = Vec::new();
    let (mut depth, mut in_string, mut escaped, mut begin) = (0usize, false, false, 0usize);
    for (offset, &byte) in file[start..].iter().enumerate() {
        let index = start + offset;
        if in_string {
            match (escaped, byte) {
                (true, _) => escaped = false,
                (false, b'\\') => escaped = true,
                (false, b'"') => in_string = false,
                _ => {}
            }
            continue;
        }
        match byte {
            b'"' => in_string = true,
            b'[' | b'{' => {
                depth += 1;
                if depth == 2 {
                    begin = index;
                }
            }
            b']' | b'}' => {
                depth -= 1;
                if depth == 1 {
                    examples.push(file[begin..=index].to_vec());
                }
                if depth == 0 {
                    break;
                }
            }
            _ => {}
        }
    }
    examples
}
