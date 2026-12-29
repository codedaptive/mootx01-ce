// coordinator_write_path_test.rs — write-path conformance for EstateCoordinator.
//
// Tests the four write methods added in GLK-RUST-WRITE-PATH-01:
//   add_kg_fact, withdraw_kg_fact, add_diary_entry, diary_entries.
//
// Each test exercises the Rust EstateCoordinator surface against an in-memory
// estate, mirroring the Swift `VerbSurface` write-path tests. The authority
// for field semantics is the Swift verbs under Verbs/,
// Brain/GeniusLocusKit+addDiaryEntry.swift and
// Brain/GeniusLocusKit+readDiaryEntries.swift.
//
// Pieces: the KG-fact writes in `kg_facts`, the revive round-trip in
// `revive`, the diary writes and reads in `diary`, the composed round-trip in
// `round_trip`, shared setup in `support`.

mod diary;
mod kg_facts;
mod revive;
mod round_trip;
mod support;
