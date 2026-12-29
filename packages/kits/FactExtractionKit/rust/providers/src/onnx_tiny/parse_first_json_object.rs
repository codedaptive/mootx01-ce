use serde::Deserialize;

pub(super) fn parse_first_json_object<T: for<'de> Deserialize<'de>>(raw: &str) -> Result<T, String> {
    let start = raw
        .find('{')
        .ok_or_else(|| "output contains no JSON object".to_string())?;
    let mut stream = serde_json::Deserializer::from_str(&raw[start..]).into_iter::<T>();
    match stream.next() {
        Some(Ok(value)) => Ok(value),
        Some(Err(error)) => Err(format!("decode output JSON: {error}")),
        None => Err("output contains no JSON value".into()),
    }
}

#[cfg(test)]
#[path = "parse_first_json_object_tests.rs"]
mod tests;
