use super::DataDecision;

pub(crate) fn decide_data_removal(
    purge: bool,
    yes: bool,
    interactive: bool,
    offer: impl FnOnce() -> bool,
    confirm: impl FnOnce() -> bool,
) -> DataDecision {
    if !purge && !interactive {
        return DataDecision::Leave(
            "estate data left in place (non-interactive; pass --purge to remove)",
        );
    }
    if !purge && yes {
        return DataDecision::Leave(
            "estate data left in place (--yes without --purge; pass --purge --yes to remove)",
        );
    }
    if !purge && !offer() {
        return DataDecision::Leave("estate data left in place");
    }
    if purge && yes {
        return DataDecision::Trash;
    }
    if !interactive {
        return DataDecision::Leave(
            "estate data left in place (--purge needs --yes when non-interactive)",
        );
    }
    if confirm() {
        DataDecision::Trash
    } else {
        DataDecision::Aborted
    }
}
