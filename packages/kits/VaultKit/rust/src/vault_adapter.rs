//! VaultAdapter — the modular adapter seam: vault files ⇄ `NoteIR`.
//!
//! `VaultAdapter` is the one place where a concrete vault format is taught
//! how to read itself into the canonical `NoteIR` and write `NoteIR` back out.
//! The implementors are `ObsidianAdapter`, `ExchangeAdapter` and `MemPalaceChromaAdapter`.
//! Everything above this seam — `DrawerMapping` and `VaultBridge` — is
//! format-agnostic and never names a concrete adapter, so a new format adds
//! one `VaultAdapter` implementor with no change to the core.
//!
//! Both methods touch the filesystem and therefore return `Result`.
//! Both are pure with respect to the substrate — an adapter never reaches
//! a `Drawer`, a verb, or a coordinator.

mod adapter;
mod vault_progress;

pub use adapter::VaultAdapter;
pub use vault_progress::VaultProgress;
