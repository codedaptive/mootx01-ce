// codechi:test zit
use crate::graph_path_bytes::graph_path_bytes;
use crate::remove_cached_graph;

#[test]
fn a_utf8_graph_path_compares_as_its_text() {
    let scratch = crate::test_setup::ScratchDir::new("utf8");
    let dir = scratch.path();
    let graph = dir.join("assets").join("Arctic-r1_l32.onnx");
    let text = graph.to_str().unwrap();
    assert_eq!(graph_path_bytes(&graph), Some(text.as_bytes()));
    std::fs::create_dir_all(dir.join("cache").join("111")).unwrap();
    std::fs::write(dir.join("cache").join("111").join("model.txt"), text).unwrap();
    std::fs::create_dir_all(dir.join("cache").join("222")).unwrap();
    std::fs::write(dir.join("cache").join("222").join("model.txt"), format!("{text}x")).unwrap();
    assert_eq!(remove_cached_graph(&dir.join("cache"), &graph).unwrap(), 1);
    assert!(!dir.join("cache").join("111").exists() && dir.join("cache").join("222").exists());
}
