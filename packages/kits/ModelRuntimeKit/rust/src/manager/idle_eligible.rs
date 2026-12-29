use super::Inner;

pub(super) fn idle_eligible(state:&Inner,package:&str)->bool {
    !state.unloading.contains(package) && !state.busy.contains(package)
        && !state.leases.values().any(|lease|lease.reservation.package_id==package)
        && !state.active.values().any(|(active,_,_)|active==package)
}
