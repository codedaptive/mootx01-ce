//! Rust coverage for the nine v2 `moot_memory_search` arguments.
//!
//! Each argument is tested through the full v2 dispatch path (Dispatcher).
//! Accepted values succeed (isError:false); unknown values fail closed with
//! the exact error text the tests pin. Type-wrong values (frontier_k
//! as string, explain as string) produce a -32602 JSONRPC decode error.
//! The catalog section verifies that each argument is declared in the
//! memory_search descriptor.
//!
//! The tests live in `aria_v2_memory_search_arg_tests/`: one file per argument
//! plus the catalog check, with the dispatch helpers in `support.rs`.

mod support;

mod answer;
mod catalog;
mod door;
mod explain;
mod filter;
mod frontier_k;
mod media_type;
mod ordering;
mod scoring;
mod wing;
