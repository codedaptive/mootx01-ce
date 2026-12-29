use std::fs;
use std::sync::{Arc, Mutex};

use super::{apply_replace, TrashPath};
use crate::test_support::ScratchDir;

#[test]
fn apply_replace_trashes_existing_files_in_order_before_history() {
    let dir = ScratchDir::new("apply-replace");
    let files = [dir.join("estate.sqlite"), dir.join("missing"), dir.join("db.key")];
    let mgr = dir.join("moot-mgr");
    fs::create_dir_all(&mgr).unwrap();
    fs::write(&files[0], b"estate").unwrap();
    fs::write(&files[2], b"key").unwrap();
    for (case, response, expected_paths, expected_result) in [
        ("success", Ok(()), vec![files[0].clone(), files[2].clone(), mgr], Ok(())),
        ("first failure", Err("boom"), vec![files[0].clone()], Err(format!("cannot trash {}: boom", files[0].display()))),
    ] {
        let paths = Arc::new(Mutex::new(Vec::new()));
        let recorded = Arc::clone(&paths);
        let trash: TrashPath = Box::new(move |path| {
            recorded.lock().unwrap().push(path.to_path_buf());
            response.map_err(String::from)
        });
        assert_eq!(apply_replace(&files, &dir, &trash), expected_result, "{case}");
        assert_eq!(*paths.lock().unwrap(), expected_paths, "{case}");
    }
}
