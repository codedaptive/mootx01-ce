//! VaultBridge, ImportReport, and ExportReport — the public facade.
//!
//! `VaultBridge` is a thin facade: a `VaultAdapter` handles file ⇄ `NoteIR`,
//! and `DrawerMapping` handles `NoteIR` ⇄ substrate. The bridge fuses the two
//! into one operation per MOOT.
//!
//! `now` is always passed by the caller — never read from the wall clock
//! internally — so the bridge is deterministic. The caller supplies a
//! milliseconds-since-epoch integer.
//!
//! ## Audit receipts
//!
//! Every successful export and import run writes one receipt into the
//! estate's diary — "what left, where, when, how many." The bitmap-audit
//! trail is per-row and cannot carry an estate-level payload, so receipts
//! use the diary: the estate-level event log whose `Migration` event class
//! exists for exactly this.

use std::sync::{Arc, Mutex};

use crate::drawer_mapping::DrawerMapping;
use genius_locus_kit::coordinator::EstateCoordinator;

mod bridge_adapter;
mod bridge_adapter_views;
mod drawer_state;
mod existing_drawer_state;
mod existing_sensitivity_by_lineage;
mod existing_tombstoned_lineage_ids;
mod existing_tunnel_signatures;
mod export;
mod export_report;
mod export_withholding;
mod import_mem_palace;
mod import_notes;
mod import_notes_per_item;
mod import_report;
mod import_tail;
mod import_vault;
mod import_vault_filtered;
mod import_vault_in_window;
mod import_vault_reconciling;
mod missing_paths;
mod notes_import_params;
mod per_item_import_state;
mod receipt_agent_name;
mod reconcile_selection;
mod record_dropped_fields;
mod vault_bridge_new;
mod with_withholding_adapter;
mod write_receipt;

pub use export_report::ExportReport;
pub use import_report::ImportReport;

use bridge_adapter::BridgeAdapter;

pub struct VaultBridge {
    coordinator: Arc<Mutex<EstateCoordinator>>,
    adapter: BridgeAdapter,
    mapping: DrawerMapping,
}
