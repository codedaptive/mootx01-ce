use std::collections::{BTreeMap, HashMap, HashSet};

use persistence_kit::predicate::StoragePredicate;
use persistence_kit::{RowStore, StorageResult};
use persistence_kit::types::{Column, StorageRow, TypedValue};
use uuid::Uuid;

use crate::KGFactForeignKeyResolver;

mod kg_fact_identity_backfill_report;
mod known_host_identities;
mod run;
mod fact_id_predicate;
mod text_value;
mod bitmap_value;

pub use kg_fact_identity_backfill_report::KGFactIdentityBackfillReport;
pub use known_host_identities::KNOWN_HOST_IDENTITIES;
pub(crate) use run::run;
use fact_id_predicate::fact_id_predicate;
use text_value::text_value;
use bitmap_value::bitmap_value;

#[cfg(test)]
mod tests;
