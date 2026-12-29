//! ExchangeAdapter — the first programmatic-tool adapter.
//!
//! Both directions of the MOOT exchange format v1 (our canonical
//! interchange JSON): `to_ir`/`decode` read it into the canonical
//! `NoteIR`, and `from_ir`/`encode` write `NoteIR` back out as an
//! exchange document. This adapter is the single owner of the export codec:
//! mass import is
//! exclusively adapter → `VaultBridge::import_vault`, and mass export is
//! `VaultBridge::export` → adapter, which applies the privacy-tier
//! rules and writes the audit receipt BEFORE the adapter sees the notes.
//!
//! Adapters are pure transforms (`tool format ⇄ NoteIR`): no process
//! spawning, no network I/O. `to_ir`/`from_ir` touch the filesystem only
//! to read/write the export file the caller points at; `decode` and
//! `encode` are the pure byte-level transforms the ARIA_MCP server uses
//! when the export rides the wire instead of disk.
//!
//! Export shape (minimal documented form, extended-field keys optional):
//!
//! ```json
//! {
//!   "name": String,
//!   "entries": [
//!     {
//!       "id": String,                 // → stable_source_key
//!       "content": String,            // → body (one markdown block)
//!       "tags": [String]?,            // → tags ([] when absent)
//!       "facts": [FactIR]?,           // → facts ([] when absent)
//!       "pathComponents": [String]?,  // → path_components ([] when absent)
//!       "scope": {String: String}?,   // → scope ({} when absent)
//!       "kind": String?               // → kind ("note" when absent)
//!     }
//!   ]
//! }
//! ```

mod adapter;
mod decode;
mod encode;
mod exchange_export;
mod vault_adapter_impl;

pub use adapter::ExchangeAdapter;
pub use exchange_export::ExchangeExport;
