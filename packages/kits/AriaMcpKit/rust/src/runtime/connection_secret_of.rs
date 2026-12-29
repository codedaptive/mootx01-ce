use crate::server::RuntimeEstate;

pub(super) fn connection_secret_of(estate: &RuntimeEstate) -> Option<String> {
    match estate {
        RuntimeEstate::Postgresql { connection_string, .. } => Some(connection_string.clone()),
        _ => None,
    }
}
