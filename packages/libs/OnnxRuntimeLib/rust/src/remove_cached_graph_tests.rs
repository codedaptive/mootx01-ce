// codechi:test zit
#[cfg(unix)]
use crate::graph_path_bytes::graph_path_bytes;
#[cfg(unix)]
use crate::remove_cached_graph;

#[cfg(unix)]
#[test]
fn only_the_graphs_own_entry_is_removed() {
    let scratch = crate::test_setup::ScratchDir::new("cache");
    let dir = scratch.path();
    let graph = dir.join("assets/Arctic-r1_l32.onnx");
    for (name, model) in [("111", graph.to_string_lossy().into_owned()), ("222", "/other/Arctic-r1_l64.onnx".into()),
                          ("abc", graph.to_string_lossy().into_owned())] {
        std::fs::create_dir_all(dir.join("cache").join(name)).unwrap();
        std::fs::write(dir.join("cache").join(name).join("model.txt"), model).unwrap();
    }
    std::fs::create_dir_all(dir.join("outside")).unwrap();
    std::fs::write(dir.join("outside/model.txt"), graph.to_string_lossy().as_bytes()).unwrap();
    std::os::unix::fs::symlink(dir.join("outside"), dir.join("cache/333")).unwrap();
    assert_eq!(remove_cached_graph(&dir.join("cache"), &graph).unwrap(), 1);
    assert!(!dir.join("cache/111").exists());
    assert!(dir.join("cache/222").exists() && dir.join("cache/abc").exists() && dir.join("outside/model.txt").exists());
    assert_eq!(remove_cached_graph(&dir.join("absent"), &graph).unwrap(), 0);
}

#[cfg(unix)]
#[test]
fn an_unreadable_entry_is_skipped_not_failed() {
    use std::os::unix::fs::PermissionsExt;
    let scratch = crate::test_setup::ScratchDir::new("neighbour");
    let dir = scratch.path();
    let graph = dir.join("assets/Arctic-r1_l32.onnx");
    std::fs::create_dir_all(dir.join("cache/111")).unwrap();
    std::fs::write(dir.join("cache/111/model.txt"), graph_path_bytes(&graph).unwrap()).unwrap();
    std::fs::create_dir_all(dir.join("cache/100")).unwrap();
    std::fs::write(dir.join("cache/100/model.txt"), vec![0xff_u8; graph.as_os_str().len()]).unwrap();
    std::fs::create_dir_all(dir.join("cache/105")).unwrap();
    std::fs::write(dir.join("cache/105/model.txt"), graph_path_bytes(&graph).unwrap()).unwrap();
    std::fs::set_permissions(dir.join("cache/105/model.txt"), std::fs::Permissions::from_mode(0o000)).unwrap();
    let removed = remove_cached_graph(&dir.join("cache"), &graph).unwrap();
    assert_eq!(removed, 1);
    assert!(!dir.join("cache/111").exists() && dir.join("cache/100").exists());
    let _ = std::fs::set_permissions(dir.join("cache/105/model.txt"), std::fs::Permissions::from_mode(0o644));
}

#[cfg(unix)]
#[test]
fn a_non_utf8_graph_path_matches_its_exact_bytes() {
    use std::os::unix::ffi::OsStrExt;
    let scratch = crate::test_setup::ScratchDir::new("non-utf8");
    let dir = scratch.path();
    let graph = dir.join(std::ffi::OsStr::from_bytes(b"Arctic-\xff.onnx"));
    let exact = graph.as_os_str().as_bytes().to_vec();
    std::fs::create_dir_all(dir.join("cache/111")).unwrap();
    std::fs::write(dir.join("cache/111/model.txt"), &exact).unwrap();
    std::fs::create_dir_all(dir.join("cache/222")).unwrap();
    std::fs::write(dir.join("cache/222/model.txt"), graph.to_string_lossy().as_bytes()).unwrap();
    assert_eq!(remove_cached_graph(&dir.join("cache"), &graph).unwrap(), 1);
    assert!(!dir.join("cache/111").exists() && dir.join("cache/222").exists());
}

#[cfg(unix)]
#[test]
fn a_failed_removal_does_not_stop_the_next_one() {
    use crate::OnnxRuntimeError;
    use std::os::unix::fs::PermissionsExt;
    let scratch = crate::test_setup::ScratchDir::new("refused");
    let dir = scratch.path();
    let graph = dir.join("assets/Arctic-r1_l32.onnx");
    for name in ["333", "111", "555", "222", "666", "444", "777"] {
        std::fs::create_dir_all(dir.join("cache").join(name)).unwrap();
        std::fs::write(dir.join("cache").join(name).join("model.txt"), graph_path_bytes(&graph).unwrap()).unwrap();
    }
    let refused = ["111", "222", "333", "444", "555", "666"].map(|name| dir.join("cache").join(name));
    for path in &refused {
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o555)).unwrap();
    }
    let listed: Vec<_> =
        std::fs::read_dir(dir.join("cache")).unwrap().map(|e| e.unwrap().path()).filter(|p| refused.contains(p)).collect();
    let result = remove_cached_graph(&dir.join("cache"), &graph);
    for path in &refused {
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    assert_ne!(listed, refused.to_vec(), "read_dir already lists in path order");
    let Err(OnnxRuntimeError::CacheDirNotRemoved { entries }) = result else { panic!("{result:?}") };
    let failed: Vec<_> = entries.iter().map(|(path, _)| path.clone()).collect();
    assert_eq!(failed, refused.to_vec());
    assert!(refused.iter().all(|path| path.exists()));
    assert!(!dir.join("cache/777").exists());
}
