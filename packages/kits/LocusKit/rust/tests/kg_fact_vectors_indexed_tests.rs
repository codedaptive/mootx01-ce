//! KGFact operational bit 14 (`FACT_VECTORS_INDEXED_FLAG`): the fact twin of
//! drawer bit 27. It says the fact's two span vectors exist under the active
//! encoder model, and it drives two debt predicates: an active fact with the
//! bit clear owes its vectors; a retired fact with the bit set still holds
//! vectors that must be deleted. Most tests run on both the SQLite and
//! in-memory stores through `each_store`; the rest name the backend they use.
//!
//! Failure modes pinned:
//!   1. The bit is at position 14 and decodes independently of the five
//!      §5.6 axes below it.
//!   2. An insert never carries the bit, whatever the caller's value held
//!      (a copied or exported bitmap must not claim vectors that do not exist).
//!   3. Set and clear touch bit 14 only, and report 0 when nothing changes.
//!   4. The debt batch and count see active facts with the bit clear, in id
//!      order, paged; retired facts are never owed.
//!   5. A retired fact with the bit set is a holder, read in id order, paged;
//!      clearing the bit ends it.
//!   6. The withdrawal gate admits a prior bitmap carrying the bit.
//!   7. `EncoderModelStore::activate` clears the bit on every ACTIVE fact and
//!      leaves it on retired holders, whose rows the sweep still has to delete.
//!   8. Every retire sets the bit on the retired row (`withdraw_kg_fact` and
//!      the extraction publication's replacement retire), whatever it read
//!      before, so a fact whose bit an activation cleared cannot retire with
//!      rows the sweep never sees.
//!
//!   9. An ACTIVE kg_facts row applied by sync (`InboundSyncStorage`'s
//!      `upsert_sync` / `insert_sync`) arrives with the bit clear, every other
//!      bit kept, and owes its vectors here.
//!  10. A RETIRED kg_facts row applied by sync arrives with the bit set, so
//!      this device's rows are swept.
//!
//! Pins 9 and 10 run through LocusKit's inbound seam (`locus_kit::inbound_sync`).
//!
//! The tests live in `kg_fact_vectors_indexed_tests/`, one file per behaviour; the
//! shared fact builder and `each_store` are in `support.rs`.

mod support;
mod bit_layout;
mod debt;
mod retire_sets_the_bit;
mod undeclared_state_raw;
mod estate_pass_throughs;
mod sync_arrival;
