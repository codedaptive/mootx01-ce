use std::fs;
use std::sync::{Arc, Mutex};

use super::{trash_mgr_store, TrashPath};
use crate::test_support::ScratchDir;

#[test]
fn trash_mgr_store_only_requests_existing_history() {
    let dir = ScratchDir::new("trash-mgr-store");
    let mgr = dir.join("moot-mgr");
    fs::create_dir(&dir).unwrap();
    for (case, present, response, expected_paths, expected_result) in [
        ("absent", false, Ok(()), vec![], Ok(())),
        ("present", true, Ok(()), vec![mgr.clone()], Ok(())),
        ("failure", true, Err("boom"), vec![mgr.clone()], Err(format!("cannot trash {}: boom", mgr.display()))),
    ] {
        if present {
            fs::create_dir_all(&mgr).unwrap();
        }
        let paths = Arc::new(Mutex::new(Vec::new()));
        let recorded = Arc::clone(&paths);
        let trash: TrashPath = Box::new(move |path| {
            recorded.lock().unwrap().push(path.to_path_buf());
            response.map_err(String::from)
        });
        assert_eq!(trash_mgr_store(&dir, &trash), expected_result, "{case}");
        assert_eq!(*paths.lock().unwrap(), expected_paths, "{case}");
    }
}
