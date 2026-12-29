use persistence_kit::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use substrate_types::Fingerprint256;

pub(crate) fn fixture() -> (Fingerprint256, Vec<u8>) {
    let row = include_str!("../../../Tests/Conformance/postgres_bind_values.tsv")
        .lines().find(|line| line.starts_with("fingerprint\tascending-bytes\t")).unwrap();
    let fields: Vec<_> = row.split('\t').collect();
    assert_eq!(fields.len(), 4);
    let blocks: Vec<_> = fields[2].split('.').map(|s| u64::from_str_radix(s, 16).unwrap()).collect();
    assert_eq!(blocks.len(), 4);
    let bytes = fields[3].as_bytes().chunks_exact(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()).collect();
    (Fingerprint256::new(blocks[0], blocks[1], blocks[2], blocks[3]), bytes)
}

pub(crate) fn schema() -> SchemaDeclaration {
    SchemaDeclaration::new("FingerprintStorage", 1, vec![TableDeclaration::new(
        "items", vec![ColumnDeclaration::text("id"), ColumnDeclaration::fingerprint("fp")], vec!["id".into()],
    )])
}
