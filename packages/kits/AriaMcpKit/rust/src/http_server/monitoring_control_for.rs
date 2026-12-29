//! `monitoring_control_for`: the HTTP dispatcher's monitoring control.

use std::sync::Arc;

use crate::monitoring_control::{MonitoringControl, StatsStoreMonitoringControl};
use observer_sink::StatsStore;

/// The monitoring control a dispatcher served over HTTP is built with: the
/// concrete `StatsStoreMonitoringControl` over `stats_store`, handed on as a
/// `MonitoringControl` trait object. `None` when no stats store is configured
/// (stdio, provision-less contexts).
pub(crate) fn monitoring_control_for(stats_store: Option<&Arc<StatsStore>>) -> Option<Arc<dyn MonitoringControl>> {
    stats_store.map(|store| {
        Arc::new(StatsStoreMonitoringControl::new(Arc::clone(store))) as Arc<dyn MonitoringControl>
    })
}
