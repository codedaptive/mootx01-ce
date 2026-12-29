use observer_sink::StatsStore;

use crate::dispatcher::Dispatcher;

pub(crate) struct AriaHostRoutes<'a> {
    pub(super) dispatcher: &'a Dispatcher,
    pub(super) stats_store: Option<&'a StatsStore>,
}
