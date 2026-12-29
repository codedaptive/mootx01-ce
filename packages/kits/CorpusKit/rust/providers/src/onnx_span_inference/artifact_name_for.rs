pub fn artifact_name_for(model_id: &str) -> String {
    match model_id {
        "arctic-embed-s-w60" => "ArcticEmbedS".to_string(),
        "minilm-l6-v2-w60" => "MiniLM-L6-v2".to_string(),
        "ms-marco-minilm-l6-cross-v1" => "MsMarcoMinilmL6CrossV1".to_string(),
        other => other.to_string(),
    }
}
