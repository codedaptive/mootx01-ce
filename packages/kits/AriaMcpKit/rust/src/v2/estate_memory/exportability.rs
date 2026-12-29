use locus_kit::adjectives::AdjectiveExportability;

use crate::v2::core_memory::V2Exportability;

pub(super) fn exportability(value: V2Exportability) -> AdjectiveExportability { match value { V2Exportability::Private => AdjectiveExportability::Private, V2Exportability::Public => AdjectiveExportability::Public } }
