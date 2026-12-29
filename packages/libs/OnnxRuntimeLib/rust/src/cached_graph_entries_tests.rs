// codechi:test zit
#[cfg(unix)]
use crate::cached_graph_entries;

#[cfg(unix)]
#[test]
fn only_numbered_folders_holding_the_graph_are_listed_in_path_order() {
    let scratch = crate::test_setup::ScratchDir::new("entries");
    let dir = scratch.path();
    let graph = dir.join("assets/Arctic-r1_l32.onnx");
    let mine = graph.to_string_lossy().into_owned();
    let other = mine.replace("_l32", "_l64");
    assert_eq!(other.len(), mine.len());
    for (name, model) in [("333", mine.as_str()), ("111", mine.as_str()), ("222", mine.as_str()),
                          ("abc", mine.as_str()), ("555", other.as_str())] {
        std::fs::create_dir_all(dir.join("cache").join(name)).unwrap();
        std::fs::write(dir.join("cache").join(name).join("model.txt"), model).unwrap();
    }
    std::fs::write(dir.join("cache/444"), &mine).unwrap();
    let matching = ["111", "222", "333"].map(|name| dir.join("cache").join(name));
    let listed: Vec<_> =
        std::fs::read_dir(dir.join("cache")).unwrap().map(|e| e.unwrap().path()).filter(|p| matching.contains(p)).collect();
    assert_ne!(listed, matching.to_vec(), "read_dir already lists in path order");
    let cases = [
        ("cache", matching.to_vec()),
        ("absent", vec![]),
    ];
    for (cache, expected) in cases {
        assert_eq!(cached_graph_entries(&dir.join(cache), &graph).unwrap(), expected, "{cache}");
    }
}
