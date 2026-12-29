// codechi:test rit
use super::super::*;
use super::support::*;

#[test]
fn inventory_reports_default_named_and_mgr() {
    let data = tmp_home("inventory");
    let default_db = data.join("databases").join("default").join("estate.sqlite");
    let work_db = data.join("databases").join("work").join("estate.sqlite");
    let elsewhere_db = data.join("elsewhere").join("scratch").join("estate.sqlite");
    let named = vec![work_db.clone(), elsewhere_db];
    assert_eq!(data_inventory(Some(&default_db), &named, &data.join("missing")), None);
    // Empty dir → nothing worth prompting about.
    assert_eq!(data_inventory(Some(&default_db), &named, &data), None);
    std::fs::create_dir_all(default_db.parent().unwrap()).unwrap();
    std::fs::write(&default_db, b"x").unwrap();
    // A registered estate counts only when its database file exists.
    std::fs::create_dir_all(work_db.parent().unwrap()).unwrap();
    std::fs::write(&work_db, b"x").unwrap();
    std::fs::create_dir_all(data.join("moot-mgr")).unwrap();
    std::fs::write(data.join("moot-mgr").join("stats.sqlite"), b"x").unwrap();
    let inv = data_inventory(Some(&default_db), &named, &data).unwrap();
    assert!(inv.contains("default estate database"), "{inv}");
    assert!(inv.contains("1 named estate(s)"), "{inv}");
    assert!(inv.contains("moot-mgr history database"), "{inv}");
}
