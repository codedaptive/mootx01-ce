//! `hand_off`: the one dispatcher a serve builds and its one manager-lane
//! capability, handed to the host's hook before the transport serves it.

use std::sync::Arc;

use crate::community_handler::ManagerLaneCapability;
use crate::dispatcher::Dispatcher;
use crate::monitoring_control::MonitoringControl;
use crate::server::{dispatcher_from_config, ServerConfig};

use super::StopSignalCloser;

/// Build the serve's dispatcher and hand it to `on_dispatcher`.
///
/// In order: the community handler (when `config` carries one) is attached to
/// the default estate, the estate this serve opened (mounts are not attached);
/// the dispatcher is built through `dispatcher_from_config`, the one
/// construction path, and given a new stop signal; `on_dispatcher` is called
/// once with a clone of the `Arc` and the serve's one `ManagerLaneCapability`,
/// issued here and nowhere else in production. The caller serves the returned `Arc` and
/// closes the returned closer when its open lane stops.
pub(crate) fn hand_off(
    config: ServerConfig,
    monitoring_control: Option<Arc<dyn MonitoringControl>>,
    on_dispatcher: impl FnOnce(Arc<Dispatcher>, ManagerLaneCapability) + Send,
) -> (Arc<Dispatcher>, StopSignalCloser) {
    if let Some(handler) = &config.community_handler {
        handler.attach_estate(Arc::clone(&config.registry.coord), config.registry.default.handle.clone());
    }
    let (closer, signal) = StopSignalCloser::new();
    let dispatcher = Arc::new(dispatcher_from_config(config, monitoring_control).with_stop_signal(signal));
    on_dispatcher(Arc::clone(&dispatcher), ManagerLaneCapability::issue());
    (dispatcher, closer)
}
