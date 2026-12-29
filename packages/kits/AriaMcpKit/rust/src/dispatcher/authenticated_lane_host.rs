use crate::community_handler::AuthenticatedLane;

use super::Dispatcher;

pub(super) struct AuthenticatedLaneHost<'a> {
    pub(super) dispatcher: &'a Dispatcher,
    pub(super) lane: &'a AuthenticatedLane,
}
