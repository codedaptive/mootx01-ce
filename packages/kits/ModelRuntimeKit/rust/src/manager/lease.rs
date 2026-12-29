use std::collections::BTreeSet;
use uuid::Uuid;
use super::RuntimeReservation;

pub(super) struct Lease { pub(super) reservation:RuntimeReservation,pub(super) sessions:BTreeSet<Uuid> }
