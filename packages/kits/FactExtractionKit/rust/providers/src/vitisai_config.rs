use serde_json::{json, Value};

pub(crate) fn vitisai_config(experiment_features: &[String]) -> Value {
    json!({"passes": [{"name": "vaiml_partition", "vaiml_config": {"experiment_features": experiment_features}}]})
}

#[cfg(test)]
#[path = "vitisai_config_tests.rs"]
mod tests;
