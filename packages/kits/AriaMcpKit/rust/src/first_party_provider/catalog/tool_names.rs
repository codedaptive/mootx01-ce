//! The provider's public operation names.

use std::collections::BTreeSet;

use super::DESCRIPTORS;

/// The provider's public names, the callable set its `moot_list_lenses` reads.
pub(crate) fn tool_names() -> BTreeSet<String> {
    DESCRIPTORS.iter().map(|descriptor| descriptor.public_name.clone()).collect()
}
