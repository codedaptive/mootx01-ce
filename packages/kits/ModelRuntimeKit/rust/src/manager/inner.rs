use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use uuid::Uuid;
use super::{ExternalRuntimeAllocation, Lease, Loaded, Registration, RuntimeSession, Waiter};

pub(super) struct Inner { pub(super) limit_bytes:i64, pub(super) registered:BTreeMap<String,Registration>,pub(super) leases:BTreeMap<Uuid,Lease>,
    pub(super) sessions:BTreeMap<Uuid,RuntimeSession>,pub(super) loaded:BTreeMap<String,Loaded>,
    pub(super) active:BTreeMap<Uuid,(String,Uuid,Arc<AtomicBool>)>,pub(super) busy:BTreeSet<String>,pub(super) waiters:Vec<Waiter>,
    pub(super) external:BTreeMap<String,ExternalRuntimeAllocation>,pub(super) unloading:BTreeSet<String>,
    pub(super) adapter_charges:BTreeMap<String,i64> }
