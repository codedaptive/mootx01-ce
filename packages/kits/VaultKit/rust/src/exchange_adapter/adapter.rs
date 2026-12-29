//! `ExchangeAdapter` and its constructor; named `adapter.rs` so the folder module does not repeat its own name (clippy `module_inception`).

/// Decodes the external memory-tool JSON export into `[NoteIR]`.
#[derive(Debug, Default, Clone, Copy)]
pub struct ExchangeAdapter;

impl ExchangeAdapter {
    pub fn new() -> Self {
        Self
    }
}
