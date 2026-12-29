use super::postgres_secret_forms::REDACTED;
use super::PostgresSecretForms;

pub(crate) fn postgres_configuration_host(connection_string: &str) -> String {
    let host = url_host(connection_string).unwrap_or(REDACTED);
    if PostgresSecretForms::new(connection_string).redact(host) != host {
        return REDACTED.to_owned();
    }
    host.to_owned()
}

fn url_host(connection_string: &str) -> Option<&str> {
    let rest = connection_string
        .strip_prefix("postgres://")
        .or_else(|| connection_string.strip_prefix("postgresql://"))?;
    let authority = rest.split(['/', '?']).next().unwrap_or("");
    let hostport = authority.rsplit_once('@').map_or(authority, |(_, hostport)| hostport);
    let host = if hostport.starts_with('[') {
        hostport.find(']').map_or(hostport, |end| &hostport[..=end])
    } else {
        hostport.split_once(':').map_or(hostport, |(host, _)| host)
    };
    Some(if host.is_empty() { "localhost" } else { host })
}
