//! `classification`: a classifier input line as a classification request.

/// A classifier input line: `text`, `labels` [`id`, `text`], `multiLabel`,
/// `taskRecipe`, `limit`, every one required.
pub(super) fn classification(line: &str) -> Result<model_runtime_kit::ClassificationRequest, String> {
    let value: serde_json::Value = serde_json::from_str(line).map_err(|e| format!("a classifier line: {e}"))?;
    let text = |key: &str| value[key].as_str().map(String::from).ok_or_else(|| format!("a classifier line needs {key}"));
    let labels = value["labels"].as_array().ok_or("a classifier line needs labels")?.iter()
        .map(|label| Ok(model_runtime_kit::RuntimeLabel { id: label["id"].as_str().ok_or("a label needs id")?.into(),
            text: label["text"].as_str().ok_or("a label needs text")?.into() }))
        .collect::<Result<Vec<_>, String>>()?;
    let multi_label = value["multiLabel"].as_bool().ok_or("a classifier line needs multiLabel")?;
    let limit = value["limit"].as_u64().ok_or("a classifier line needs limit")? as usize;
    let deadline = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|e| e.to_string())?.as_millis() as i64
        + 3_600_000;
    Ok(model_runtime_kit::ClassificationRequest { request_id: uuid::Uuid::new_v4(), text: text("text")?, labels, multi_label,
        task_recipe: text("taskRecipe")?, limit, deadline_millis: deadline })
}
