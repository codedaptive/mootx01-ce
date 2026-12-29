//! `V2VaultReconcileResult`: the diff a vault reconcile reports.

use super::{V2VaultCandidate, V2VaultReconcileImportReport};

#[derive(Debug, Clone, PartialEq, Eq)] pub struct V2VaultReconcileResult { pub added: Vec<String>, pub modified: Vec<String>, pub deleted: Vec<String>, pub missing: Vec<String>, pub import_set_count: u64, pub candidate_count: u64, pub missing_count: u64, pub applied: bool, pub candidates: Vec<V2VaultCandidate>, pub import_report: Option<V2VaultReconcileImportReport> }
