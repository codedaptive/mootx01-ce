// codechi:test zut
use super::catalog_provider_name;

#[test]
fn catalog_provider_name_passes_a_name_as_its_bytes_and_refuses_an_interior_nul() {
    let rows: [(&str, Result<&[u8], i32>); 2] = [
        ("QNNExecutionProvider", Ok(b"QNNExecutionProvider")),
        ("QNN\0ExecutionProvider", Err(-2147024809)),
    ];
    for (name, expected) in rows {
        let actual = catalog_provider_name(name);
        assert_eq!(actual.as_ref().map(|name| name.as_bytes()).map_err(|hresult| *hresult), expected, "{name:?}");
    }
}
