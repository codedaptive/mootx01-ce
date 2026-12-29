use moot_mgr::manager_lane::ManagerLanePortFile;

#[test]
fn real_file_accepts_sixteen_bytes_and_refuses_seventeen_or_more() {
    let root = std::env::temp_dir().join(format!("mgr-lane-port-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir(&root).unwrap();
    let path = root.join("manager-lane.port");

    std::fs::write(&path, b"0000000000008080").unwrap();
    assert_eq!(ManagerLanePortFile::read(&path), Some(8080));
    std::fs::write(&path, b"0000000000008080\n").unwrap();
    assert_eq!(ManagerLanePortFile::read(&path), None);
    let mut long = b"0000000000008080".to_vec();
    long.extend_from_slice(&vec![b'0'; 65_536]);
    std::fs::write(&path, long).unwrap();
    assert_eq!(ManagerLanePortFile::read(&path), None);
    std::fs::write(&path, b"8080\n").unwrap();
    assert_eq!(ManagerLanePortFile::read(&path), Some(8080));
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(root).unwrap();
}
