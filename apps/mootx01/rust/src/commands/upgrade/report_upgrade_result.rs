use super::*;

pub(super) fn report_upgrade_result(result: UpgradeResult) -> bool {
    match result {
        Ok(()) => true,
        Err(UpgradeFailure::StatsStore) => false,
        Err(failure) => { eprintln!("{failure}"); false }
    }
}
