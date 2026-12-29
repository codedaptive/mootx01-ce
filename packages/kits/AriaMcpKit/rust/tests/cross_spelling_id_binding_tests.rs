//! Cross-spelling id binding at the MCP boundary (S-238 option A).
//!
//! The two ports store a UUID id in different letter cases: Rust writes the
//! lowercase `Uuid::to_string`, Swift the uppercase `uuidString`. Every
//! AriaMcpKit lookup on a LocusKit id column goes through LocusKit's shared
//! lookup (`locus_kit::id_binding`), so a drawer stored in Swift's spelling is
//! found by every operation, a reference the surface writes carries the
//! drawer's stored spelling, and the wire still prints canonical lowercase.
//!
//! Every test is a real `tools/call` through `Dispatcher::handle`. A
//! Swift-spelled drawer is planted by cloning a drawer filed through the wire
//! and re-inserting it under the uppercase spelling of a UUID that contains
//! hex letters, so the two spellings differ. The Swift twins carry the
//! camelCase of the same names (R-14).

macro_rules! args {
    ( $( $k:expr => $v:expr ),+ $(,)? ) => {{
        let mut m: BTreeMap<String, JsonValue> = BTreeMap::new();
        $( m.insert($k.to_string(), JsonValue::try_from(serde_json::json!($v)).unwrap()); )+
        m
    }};
}

mod support;
mod memory_mutations;
mod surface_references;
mod edge_reads;
mod fact_source_reads;
mod lens_hydration;
mod lens_successors;
mod review_tunnel;
