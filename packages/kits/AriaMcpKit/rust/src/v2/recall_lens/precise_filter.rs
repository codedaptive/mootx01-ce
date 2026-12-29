use locus_kit::filter::Filter;

use crate::v2::codec::V2InvalidArgument;

use super::V2PreciseRecallFailure;

/// The recall verbs' base filter: the caller's named filter ANDed with the
/// call's start_date / end_date window, so every recall
/// verb applies the window before its fetch.
pub(super) fn precise_filter(raw: Option<&str>) -> Result<Filter, V2PreciseRecallFailure> {
    let named = match raw {
        None | Some("currentlyBelieve") => Filter::CurrentlyBelieve,
        Some("unconfirmed") => Filter::Unconfirmed,
        Some("userConfirmed") => Filter::UserConfirmed,
        Some("exportable") => Filter::Exportable,
        Some("contained") => Filter::Contained,
        Some(value) => return Err(V2PreciseRecallFailure::Invalid(
            V2InvalidArgument::new("$.filter", format!("Unknown filter '{}'.", crate::v2::codec::echo(value))),
        )),
    };
    crate::v2::event_window::apply(named).map_err(|e| {
        V2PreciseRecallFailure::Invalid(V2InvalidArgument::new(format!("$.{}", e.path), e.message))
    })
}
