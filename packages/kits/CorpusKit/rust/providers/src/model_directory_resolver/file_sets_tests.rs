// codechi:test zut
use super::file_sets;

#[test]
fn each_model_has_one_onnx_set() {
    for (model_id, graph_dir) in [
        ("minilm-l6-v2-w60", "MiniLM-L6-v2"),
        ("arctic-embed-s-w60", "ArcticEmbedS"),
        ("ms-marco-minilm-l6-cross-v1", "MsMarcoMinilmL6CrossV1"),
    ] {
        let sets = file_sets(model_id).unwrap();
        assert_eq!(sets.len(), 1, "{model_id}");
        assert_eq!(sets[0].files, &["vocab.txt"], "{model_id}");
        assert_eq!(sets[0].graph_dir, Some(graph_dir), "{model_id}");
    }
    assert!(file_sets("unknown-model").is_none());
}
