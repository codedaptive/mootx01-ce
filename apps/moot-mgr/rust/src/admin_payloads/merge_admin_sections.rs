// `merge_admin_sections`: the union of the local and daemon sections in `GET /api/estates`.

use super::{EstateAdminEntry, EstateAdminPayload};

/// Union local and daemon sections by estate UUID, matching ASCII case-insensitively.
/// Local rows are uppercase in both ports; daemon UUID text belongs to the daemon
/// and stays as-is. Local rows retain order; the first matching daemon row wins whole.
/// Unmatched daemon rows, duplicates included, are appended in daemon order.
/// Both absent yields `None`; a present empty section stays `Some`.
pub fn merge_admin_sections(
    local: Option<&EstateAdminPayload>,
    daemon: Option<&EstateAdminPayload>,
) -> Option<EstateAdminPayload> {
    match (local, daemon) {
        (None, None) => None,
        (Some(section), None) | (None, Some(section)) => Some(section.clone()),
        (Some(local), Some(daemon)) => {
            let mut hosted: Vec<EstateAdminEntry> = local
                .hosted
                .iter()
                .map(|local_entry| {
                    daemon
                        .hosted
                        .iter()
                        .find(|daemon_entry| {
                            daemon_entry
                                .estate_uuid
                                .eq_ignore_ascii_case(&local_entry.estate_uuid)
                        })
                        .unwrap_or(local_entry)
                        .clone()
                })
                .collect();
            hosted.extend(
                daemon
                    .hosted
                    .iter()
                    .filter(|daemon_entry| {
                        !local.hosted.iter().any(|local_entry| {
                            local_entry
                                .estate_uuid
                                .eq_ignore_ascii_case(&daemon_entry.estate_uuid)
                        })
                    })
                    .cloned(),
            );
            Some(EstateAdminPayload { hosted })
        }
    }
}
