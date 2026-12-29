//! commands/serve/tests.rs — serve's unit tests, one child module per behaviour.

// The test bodies name these as `super::…`; importing them here keeps those paths resolving.
use super::check_mounted_estate::mount_missing_message;
use super::known_private_paths::known_private_paths;
use super::live_resident::live_resident;
use super::mount_provenance::mount_provenance;
use super::mount_recovery::mount_recovery;
use super::mount_recovery_type::MountRecovery;
use super::report_runtime_skipped_mount_to::report_runtime_skipped_mount_to;
use super::report_skipped_mount_to::report_skipped_mount_to;
use super::skipped_mount_line::skipped_mount_line;
use crate::core::resident_marker::ResidentMarker;

mod creation_notice;
mod mount_set;
mod provenance;
mod recovery_hint;
mod residency_source_guard;
mod resident_and_ports;
mod runtime_skip;
mod skipped_line;
mod skipped_report;
mod source_shape;
mod sqlite_estate_opening;
mod support;
