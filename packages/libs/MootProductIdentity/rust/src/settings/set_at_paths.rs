use serde_json::{Map, Value};

pub(super) fn set_at_paths(root: &mut Map<String, Value>, values: &[(&[&str], &str)]) -> Result<(), String> {
    for (path, value) in values {
        let Some((leaf, parents)) = path.split_last().filter(|(_, parents)| !parents.is_empty()) else {
            return Err("config.json key path must name a section and a key".into());
        };
        let mut object = &mut *root;
        for (depth, segment) in parents.iter().enumerate() {
            let child = object.entry(*segment).or_insert_with(|| Value::Object(Map::new()));
            let Value::Object(child) = child else {
                return Err(format!("config.json {} is not a JSON object", path[..=depth].join(".")));
            };
            object = child;
        }
        object.insert((*leaf).to_owned(), Value::String((*value).to_owned()));
    }
    Ok(())
}
