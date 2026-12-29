//! `Dispatcher::with_community_handler`: the host's community tools.

use std::sync::Arc;

use crate::community_handler::CommunityToolHandler;

use super::Dispatcher;

impl Dispatcher {
    /// Builder-style injection of the host's community tools. Only
    /// `handle_authenticated` reaches the handler; `handle` never lists or
    /// dispatches its tools.
    pub fn with_community_handler(mut self, handler: Option<Arc<dyn CommunityToolHandler>>) -> Self {
        self.community_handler = handler;
        self
    }
}
