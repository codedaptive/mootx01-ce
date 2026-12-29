use crate::{
    admit_stamp, chain_reaches_current, compiled_floor, compiled_hops, MigrationChainError,
    StampAdmission,
};
use genius_locus_kit::estate_format::EstateFormatStore;
use persistence_kit::Storage;

pub fn admit_migration_chain(
    storage: &dyn Storage,
    offline_upgrade: bool,
) -> Result<StampAdmission, MigrationChainError> {
    let stamp = EstateFormatStore::read_if_present_on(storage)?;
    let floor = compiled_floor();
    admit_stamp(stamp, floor, offline_upgrade, chain_reaches_current(floor, &compiled_hops()))
}
