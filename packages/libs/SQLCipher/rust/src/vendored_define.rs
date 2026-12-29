use crate::VendoredEngineVersionError;

pub(crate) fn vendored_define(
    source: &str,
    path: &str,
    name: &str,
) -> Result<String, VendoredEngineVersionError> {
    source
        .lines()
        .find_map(|line| {
            let tokens: Vec<&str> = line.split_whitespace().collect();
            match tokens.as_slice() {
                ["#define", token, value @ ..]
                    if line.starts_with("#define") && *token == name && !value.is_empty() =>
                {
                    Some(value.join(" "))
                }
                _ => None,
            }
        })
        .ok_or_else(|| VendoredEngineVersionError::MissingDefine {
            name: name.to_string(),
            file: path.to_string(),
        })
}
