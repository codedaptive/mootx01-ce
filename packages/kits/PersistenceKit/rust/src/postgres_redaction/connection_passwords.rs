use super::key_value_passwords::key_value_passwords;
use super::percent_decode::percent_decode;

pub(super) fn connection_passwords(connection_string: &str) -> Vec<String> {
    match connection_string
        .strip_prefix("postgres://")
        .or_else(|| connection_string.strip_prefix("postgresql://"))
    {
        Some(rest) => url_passwords(rest),
        None => key_value_passwords(connection_string),
    }
}

fn url_passwords(rest: &str) -> Vec<String> {
    let mut passwords = Vec::new();
    if let Some((credentials, _)) = rest.split_once('@') {
        if let Some((_user, password)) = credentials.split_once(':') {
            passwords.push(password.to_owned());
        }
    }
    let authority = rest.split(['/', '?']).next().unwrap_or("");
    if let Some((userinfo, _host)) = authority.rsplit_once('@') {
        if let Some((_user, password)) = userinfo.split_once(':') {
            passwords.push(password.to_owned());
        }
    }
    if let Some((_before, query)) = rest.split_once('?') {
        for pair in query.split('&') {
            let Some((key, value)) = pair.split_once('=') else {
                continue;
            };
            if percent_decode(key).as_deref().unwrap_or(key) == "password" {
                passwords.push(value.to_owned());
            }
        }
    }
    passwords
}
