//! Typed v2 monitoring write operation.
//!
//! This operation owns its strict public request. It calls the monitoring
//! control directly, then confirms the durable state with one read; it never
//! routes through a combined status-and-set runner. A confirmed write replies
//! with `V2SettingSetConfirmation::monitoring`.

mod execute;
mod monitoring_set_tool;
mod v2_monitoring_set_request;
mod v2_monitoring_set_request_impl;

pub use execute::execute;
pub use monitoring_set_tool::MONITORING_SET_TOOL;
pub use v2_monitoring_set_request::V2MonitoringSetRequest;
