//! The shared slot holding the fact-extraction cycle the fact duty worker pays
//! through. `record_fact_cycle` is its only writer after construction and
//! `current_fact_cycle` its only reader.
//!
//! The host start and every reconciler rebuild write their result here, so the
//! worker always pays through the latest build: a build that finds no extractor
//! empties the slot and the worker does nothing until a later build finds one.
//! The slot holds only an `Option`, so a poisoned lock still holds a usable
//! value and is recovered, not reported.

use std::sync::{Arc, Mutex};

use super::fact_cycle::FactCycle;

/// The latest build's cycle; `None` while the latest build found no extractor.
pub(crate) type FactCycleSlot = Arc<Mutex<Option<FactCycle>>>;
