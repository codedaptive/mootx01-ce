// codechi:test zit
// Unit group: a pure compile-time check that the types are Send + Sync; it touches no estate, clock or thread.
use std::sync::Arc;
use crate::{community_handler::CommunityToolHandler, dispatcher::Dispatcher, runtime::StopSignal};

#[test]
fn dispatcher_and_signal_and_handler_are_send_sync() {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<Dispatcher>();
    assert_send_sync::<StopSignal>();
    assert_send_sync::<Arc<dyn CommunityToolHandler>>();
}
