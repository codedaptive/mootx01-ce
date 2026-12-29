// brain/fact_extraction_duty/source_digest.rs — the hex SHA-256 digest of a
// source text.

pub(in crate::brain) fn source_digest(source: &str) -> String {
    substrate_kernel::sha256::hash(source.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
