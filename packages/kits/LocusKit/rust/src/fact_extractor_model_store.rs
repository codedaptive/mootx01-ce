use crate::drawer_operational::DrawerFeatureFlags;
use crate::error::LocusKitError;
use crate::registry_active_bit::RegistryActiveBit;
use persistence_kit::predicate::{OrderClause, OrderDirection, StoragePredicate};
use persistence_kit::types::{Column, TypedValue};
use persistence_kit::{with_transaction, IsolationLevel, Storage, StorageRow};
use std::collections::BTreeMap;
use std::sync::Arc;

mod tables;
mod fact_extractor_model_row;
mod fact_extractor_model_store_struct;
mod fact_extractor_model_store_queries;
mod fact_extractor_model_store_writes;
mod fact_extractor_model_store_template_bits;
mod clear_extraction_debt;
mod row_from;

use tables::{T_DRAWERS, T_MODELS};
pub use fact_extractor_model_row::FactExtractorModelRow;
pub use fact_extractor_model_store_struct::FactExtractorModelStore;
use clear_extraction_debt::clear_extraction_debt;
use row_from::row_from;
