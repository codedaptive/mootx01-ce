use std::collections::HashMap;
use std::sync::{Arc, Condvar, Mutex};
use super::ModelHostError;

/// One load in flight. The leader publishes its outcome into the slot and wakes
/// the condvar; each joiner holds the flight and waits until the slot is set.
pub(super) type Flight<T> = Arc<(Mutex<Option<Result<T, ModelHostError>>>, Condvar)>;

/// The loads in flight of one kind, by model or package id.
pub(super) type Flights<T> = HashMap<String, Flight<T>>;
