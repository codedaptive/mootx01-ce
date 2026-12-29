use std::sync::LazyLock;

use super::catalog::CATALOG;

pub(crate) const REVIEW_INTRODUCED_VERSION: &str = "1.3.0";
pub(crate) const EXPORTABLE_INTRODUCED_VERSION: &str = "1.2.0";
pub(crate) const ADDITIONS_INTRODUCED_VERSION: &str = "1.1.0";

pub static PROVIDER_NAME: LazyLock<&'static str> = LazyLock::new(|| CATALOG.provider_name.as_str());
pub static CONTRACT_VERSION: LazyLock<&'static str> = LazyLock::new(|| CATALOG.contract_version.as_str());
pub static PREVIOUS_CONTRACT_VERSION: LazyLock<&'static str> =
    LazyLock::new(|| CATALOG.admitted_older[0].contract_version.as_str());
pub static PREVIOUS_CAPABILITY_DIGEST: LazyLock<&'static str> =
    LazyLock::new(|| CATALOG.admitted_older[0].capability_digest.as_str());
pub static PRIOR_CONTRACT_VERSION: LazyLock<&'static str> =
    LazyLock::new(|| CATALOG.admitted_older[1].contract_version.as_str());
pub static PRIOR_CAPABILITY_DIGEST: LazyLock<&'static str> =
    LazyLock::new(|| CATALOG.admitted_older[1].capability_digest.as_str());
pub static LEGACY_CONTRACT_VERSION: LazyLock<&'static str> =
    LazyLock::new(|| CATALOG.admitted_older[2].contract_version.as_str());
pub static LEGACY_CAPABILITY_DIGEST: LazyLock<&'static str> =
    LazyLock::new(|| CATALOG.admitted_older[2].capability_digest.as_str());
pub static SUPPORTED_ARIA_VERSION: LazyLock<&'static str> =
    LazyLock::new(|| CATALOG.aria_supported_version.as_str());
