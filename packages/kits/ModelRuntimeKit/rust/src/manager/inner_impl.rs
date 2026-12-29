use std::collections::BTreeSet;
use super::{Inner, external_charge};

impl Inner {
    pub(super) fn accounted_bytes(&self)->i64 {
        // An unloading backend stays charged until its unload returns,
        // so room an unload is making is never granted before it is real.
        let packages:BTreeSet<_>=self.loaded.keys().chain(self.unloading.iter())
            .chain(self.leases.values().map(|v|&v.reservation.package_id)).collect();
        let base:i64=packages.iter().map(|id|self.registered.get(*id).map(|r|r.descriptor.estimated_peak_bytes).unwrap_or(0)).sum();
        let external:i64=self.external.values().map(external_charge).sum();
        base+self.leases.values().map(|v|v.reservation.reserved_bytes).sum::<i64>()+external
            +self.adapter_charges.values().sum::<i64>()
    }
}
