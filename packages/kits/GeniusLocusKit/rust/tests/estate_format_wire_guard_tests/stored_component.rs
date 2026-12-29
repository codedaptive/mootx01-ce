// codechi:test rit
// ---------------------------------------------------------------------------
// 1b. Stored components: the u32 range
// Past 150 lines: the u32-range probe (`Component`, `StoredProbe` and their helpers, about 140
// lines) serves only these two tests.
// ---------------------------------------------------------------------------

use std::collections::BTreeMap;
use std::sync::Arc;

use genius_locus_kit::estate_format::{EstateFormatError, EstateFormatStore, EstateFormatVersion};
use persistence_kit::{Storage, TypedValue};

use super::support::{stamped_backing, Stamp, DB, FORMAT_TABLE, NOW, SINGLETON_ID};
use crate::estate_format_write_log::{disk_state, CountingStorage, DiskState};

/// One stored component of the singleton row. Each test tampers one alone and
/// leaves the other at CURRENT.
#[derive(Clone, Copy, Debug)]
enum Component {
    Major,
    Minor,
}

impl Component {
    fn column(self) -> &'static str {
        match self {
            Component::Major => "major",
            Component::Minor => "minor",
        }
    }

    /// The version the row decodes to when this component holds `value` and
    /// the other is CURRENT.
    fn version_with(self, value: u32) -> EstateFormatVersion {
        let current = EstateFormatVersion::CURRENT;
        match self {
            Component::Major => EstateFormatVersion { major: value, ..current },
            Component::Minor => EstateFormatVersion { minor: value, ..current },
        }
    }
}

/// Overwrite the singleton row through the declared row seam the malformed
/// singleton uses. `component` takes the raw `value`; the other is CURRENT.
fn write_raw_component(backing: &Arc<dyn Storage>, component: Component, value: i64) {
    let current = EstateFormatVersion::CURRENT;
    let (major, minor) = match component {
        Component::Major => (value, i64::from(current.minor)),
        Component::Minor => (i64::from(current.major), value),
    };
    let mut values = BTreeMap::new();
    values.insert("id".to_string(), TypedValue::Text(SINGLETON_ID.to_string()));
    values.insert("major".to_string(), TypedValue::Int(major));
    values.insert("minor".to_string(), TypedValue::Int(minor));
    values.insert("updated_at".to_string(), TypedValue::Timestamp(NOW));
    backing
        .row_store()
        .upsert(FORMAT_TABLE, values, &["id".to_string()])
        .expect("write the raw format singleton");
}

/// What the reader and the gate reported on one tampered row, and what they
/// did to the estate while they ran. Both are captured before any assertion.
struct StoredProbe {
    read: Result<Option<EstateFormatVersion>, EstateFormatError>,
    gate: Result<(), EstateFormatError>,
    attempts: Vec<String>,
    before: DiskState,
    after: DiskState,
}

impl StoredProbe {
    /// The reader and the gate wrote nothing and moved no file.
    fn non_writing_violations(&self, case: &str) -> Vec<String> {
        let mut violations = Vec::new();
        if !self.attempts.is_empty() {
            violations.push(format!(
                "{case}: reader and gate must not write, the backing saw {:?}",
                self.attempts
            ));
        }
        if self.before != self.after {
            violations.push(format!(
                "{case}: reader and gate must leave the estate files byte-identical"
            ));
        }
        violations
    }
}

/// Tamper one stored component on a CURRENT estate, then run the reader and
/// the gate, each through its own counting storage.
fn probe_stored_component(component: Component, value: i64) -> StoredProbe {
    let (scratch, backing) = stamped_backing(Stamp::Current);
    write_raw_component(&backing, component, value);
    let before = disk_state(scratch.path(), DB);
    let (read_counted, read_log) = CountingStorage::wrap(Arc::clone(&backing));
    let read = EstateFormatStore::new(read_counted).read_if_present();
    let (gate_counted, gate_log) = CountingStorage::wrap(Arc::clone(&backing));
    let gate = EstateFormatStore::new(gate_counted).require_current();
    let after = disk_state(scratch.path(), DB);
    let mut attempts = read_log.attempts();
    attempts.extend(gate_log.attempts());
    StoredProbe { read, gate, attempts, before, after }
}

/// Whether a result is a Storage refusal whose reason contains "out of range".
fn is_out_of_range_storage<T>(result: &Result<T, EstateFormatError>) -> bool {
    matches!(result, Err(EstateFormatError::Storage(reason)) if reason.contains("out of range"))
}

/// The contract for a stored component outside u32: the reader and the gate
/// both refuse as Storage naming the range. Empty when the contract holds.
fn outside_u32_violations(component: Component, value: i64) -> Vec<String> {
    let case = format!("{}={value}", component.column());
    let probe = probe_stored_component(component, value);
    let mut violations = probe.non_writing_violations(&case);
    if !is_out_of_range_storage(&probe.read) {
        violations.push(format!(
            "{case}: reader must refuse as Storage naming 'out of range', got {:?}",
            probe.read
        ));
    }
    if !is_out_of_range_storage(&probe.gate) {
        violations.push(format!(
            "{case}: require_current must refuse as Storage naming 'out of range', got {:?}",
            probe.gate
        ));
    }
    violations
}

/// The contract for a stored component at u32::MAX: the reader decodes it
/// exactly, and the gate refuses the estate as Unsupported with that version
/// found.
fn at_u32_max_violations(component: Component) -> Vec<String> {
    let value = i64::from(u32::MAX);
    let case = format!("{}={value}", component.column());
    let probe = probe_stored_component(component, value);
    let found = component.version_with(u32::MAX);
    let mut violations = probe.non_writing_violations(&case);
    if probe.read != Ok(Some(found)) {
        violations.push(format!(
            "{case}: reader must decode exactly to {found}, got {:?}",
            probe.read
        ));
    }
    let unsupported: Result<(), EstateFormatError> = Err(EstateFormatError::Unsupported {
        found,
        current: EstateFormatVersion::CURRENT,
    });
    if probe.gate != unsupported {
        violations.push(format!(
            "{case}: require_current must refuse as Unsupported {{ found: {found}, current: {} }}, got {:?}",
            EstateFormatVersion::CURRENT,
            probe.gate
        ));
    }
    violations
}

/// A stored major or minor outside UInt32 is a Storage failure on the reader
/// and on the gate, never a typed Unsupported. -1 and 2^32 are the boundary
/// values the shared vectors name.
#[test]
fn stored_component_outside_u32_is_storage_failure() {
    let mut violations = Vec::new();
    for component in [Component::Major, Component::Minor] {
        for value in [-1, 4_294_967_296] {
            violations.extend(outside_u32_violations(component, value));
        }
    }
    assert!(
        violations.is_empty(),
        "stored components outside u32 must refuse as Storage naming the range:\n{}",
        violations.join("\n")
    );
}

/// The top of the u32 range is in range: the reader decodes it exactly, and
/// the gate refuses the estate as Unsupported. Pins the boundary so a range
/// check cannot over-reject it.
#[test]
fn stored_component_at_u32_max_decodes_then_is_unsupported() {
    let mut violations = Vec::new();
    for component in [Component::Major, Component::Minor] {
        violations.extend(at_u32_max_violations(component));
    }
    assert!(
        violations.is_empty(),
        "a stored component at u32::MAX must decode, then be Unsupported:\n{}",
        violations.join("\n")
    );
}
