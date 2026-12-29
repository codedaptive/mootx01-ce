use super::*;

/// A candidate for an unmatched `<value>`, after the registered lookup: a bare
/// name uses the catalog's default location and registered kind; a pathname
/// uses exactly that place and transient kind. This does not save a registration.
pub(super) fn record_for(catalog: &EstateCatalog, selector: &EstateSelector) -> EstateRecord {
    let directory = selector.directory().unwrap_or_else(|| catalog.directory_for_bare_name(&selector.name));
    let kind = if selector.path.is_none() { EstateRecordKind::Registered } else { EstateRecordKind::Transient };
    EstateRecord::with(&selector.name, directory, kind, EstateBackend::Sqlite)
}
