// slot_scope.rs: `SlotScope`, which slots an indexing pass embeds.

/// Which slots an indexing pass embeds. `All` is the ordinary path;
/// `StatelessOnly` is the migration's structural rebuild (BM25 +
/// checkpoints + stateless-slot vectors; trainable slots deferred to the
/// train + backfill phases).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlotScope {
    All,
    StatelessOnly,
}
