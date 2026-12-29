//! `render_monitoring_status`: the `moot_monitoring_status` reply.

use super::*;

pub(super) fn render_monitoring_status(
    monitoring: &str,
    meta: &crate::v2::render::V2ResultMeta,
) -> serde_json::Value {
    json!({
        "content": [{
            "type": "text",
            "text": format!("monitoring: {monitoring}\nsurface: v2 (incomplete)")
        }],
        "structuredContent": {
            "surface_version": "v2",
            "tool": "moot_monitoring_status",
            "data": { "monitoring": monitoring },
            "meta": {
                "build_id": meta.build_id,
                "capability_digest": meta.capability_digest,
                "completeness": meta.completeness,
                "effect": meta.effect
            }
        },
        "isError": false
    })
}
