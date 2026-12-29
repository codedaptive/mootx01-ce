use super::*;

pub(super) fn determine_ingest_action(
    daemon: &dyn DaemonHttp,
    port: u16,
    memory_id: Option<&str>,
    project_slug: &str,
    fname: &str,
    local_content: &str,
) -> Result<IngestAction, DaemonCallError> {
    let Some(id) = memory_id else {
        return Ok(IngestAction::CreateFresh);
    };
    let Some(record) = estate_get(daemon, port, id)? else {
        return Ok(IngestAction::CreateFresh);
    };
    if record.is_superseded {
        return Ok(IngestAction::CreateFresh);
    }
    if record.location != format!("harness-import/{project_slug}/{fname}")
        && record.location != format!("harness/{project_slug}/{fname}")
    {
        return Ok(IngestAction::CreateFresh);
    }
    if record.content == local_content {
        Ok(IngestAction::Matched(record.id))
    } else {
        Ok(IngestAction::Replace(record.location))
    }
}
