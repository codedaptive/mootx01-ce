use std::sync::LazyLock;

use super::super::catalog::CATALOG;

pub(super) static CAPABILITIES: LazyLock<Vec<&'static str>> =
    LazyLock::new(|| CATALOG.capabilities.iter().map(String::as_str).collect());
