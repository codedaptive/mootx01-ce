use super::{template_directory_digest, validate_policy, ArcticHead, StandaloneHeader};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub(crate) fn check_standalone_selector(
    directory: &Path,
    expected_template_sha256: &str,
    header: &StandaloneHeader,
) -> Result<(), String> {
    if header.schema_version != 1 || header.architecture != "arctic-cls-multihead-v1" {
        return Err("unsupported Arctic selector package manifest".into());
    }
    if expected_template_sha256.len() != 64
        || !expected_template_sha256.bytes().all(|b| b.is_ascii_hexdigit())
        || header.template_sha256 != expected_template_sha256
    {
        return Err("selector template digest mismatch".into());
    }
    if template_directory_digest(&directory.join("templates"))? != expected_template_sha256 {
        return Err("selector package template bytes mismatch".into());
    }
    validate_policy(header.threshold, header.top_k)?;
    check_heads(&header.heads)
}

fn check_heads(heads: &BTreeMap<String, ArcticHead>) -> Result<(), String> {
    let categories = heads.get("categories").ok_or("selector missing category head")?;
    for (name, head) in heads {
        if head.labels.is_empty()
            || head.labels.iter().any(|s| s.is_empty())
            || head.labels.iter().collect::<BTreeSet<_>>().len() != head.labels.len()
            || !matches!(head.kind.as_str(), "multilabel" | "categorical")
        {
            return Err(format!("invalid selector head {name}"));
        }
    }
    if categories.kind != "multilabel"
        || heads.iter().any(|(name, head)| name.starts_with("variant__") && head.kind != "multilabel")
    {
        return Err("routing heads must be multilabel".into());
    }
    Ok(())
}

#[cfg(test)]
#[path = "check_standalone_selector_tests.rs"]
mod tests;
