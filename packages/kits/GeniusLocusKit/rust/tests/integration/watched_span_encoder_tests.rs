//! Twins of Swift `anExistingWatchIsNotWrappedAgain` and
//! `aWatchFromAnEarlierOpenIsWatchedAgain`: an encoder the lane of this open
//! already watches is registered as is; a watch belongs only to the lane of
//! the open that recorded it.

use std::sync::Arc;

use corpus_kit::encoder::SpanEncoder;
use genius_locus_kit::EstateCoordinator;

use crate::span_encoder_lane_support::{install_and_read, EstateStores, ScriptedSpanEncoder};

#[test]
fn an_existing_watch_is_not_wrapped_again() {
    let stores = EstateStores::new();
    let mut coord = EstateCoordinator::new();
    let handle = stores.open(&mut coord);
    let encoder: Arc<dyn SpanEncoder> = Arc::new(ScriptedSpanEncoder::live());

    let first = install_and_read(&mut coord, &handle, Arc::clone(&encoder));
    assert!(!Arc::ptr_eq(&first, &encoder), "the encoder is registered watched");
    let second = install_and_read(&mut coord, &handle, Arc::clone(&first));
    assert!(Arc::ptr_eq(&first, &second), "the watch is registered as is");
    coord.close(&handle).expect("close");
}

#[test]
fn a_watch_from_an_earlier_open_is_watched_again() {
    let stores = EstateStores::new();
    let mut coord = EstateCoordinator::new();
    let handle = stores.open(&mut coord);
    let old = install_and_read(&mut coord, &handle, Arc::new(ScriptedSpanEncoder::live()));
    coord.close(&handle).expect("close");

    let reopened = stores.open(&mut coord);
    let new = install_and_read(&mut coord, &reopened, Arc::clone(&old));
    assert!(!Arc::ptr_eq(&old, &new), "the earlier open's watch is wrapped for this open's lane");
    coord.close(&reopened).expect("close");
}
