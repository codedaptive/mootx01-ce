use locus_kit::drawer::Drawer;
use uuid::Uuid;

use crate::estate_registry::OpenEstate;
use crate::v2::read_under_grant_audit::ReadGate;
use crate::v2::write_read_under_grant::write_read_under_grant;

/// The first `limit` of `drawers`, in order, that a reclassify read may
/// serve. Under the live grant `grant`, each restricted or secret drawer is
/// audited before it is taken and one whose audit fails is skipped, so the
/// limit counts served drawers and no drawer after it is audited. Without a
/// grant nothing is audited. A poisoned coordinator lock is an `Err`.
pub(super) fn admit_served_drawers(
    open: &OpenEstate,
    grant: Option<Uuid>,
    now_millis: i64,
    drawers: impl IntoIterator<Item = Drawer>,
    limit: usize,
) -> Result<Vec<Drawer>, ()> {
    let mut coordinator = open.coord.lock().map_err(drop)?;
    Ok(ReadGate::new(Uuid::from_bytes(open.handle.estate_uuid), grant, grant.is_some())
        .admit_up_to(drawers, limit, |candidate| {
            write_read_under_grant(&mut coordinator, &open.handle, candidate, now_millis)
        }))
}
