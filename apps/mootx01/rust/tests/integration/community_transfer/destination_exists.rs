//! Existing export destinations are denied before planning or execution can write.
//!
//! Integration group: real target directory and job sidecar.

use std::sync::Arc;

use mootx01_cli::test_support::community::transfer::{body, exported_plan, job, no_commit, InlineRunner, Scratch};
use serde_json::json;

macro_rules! create_entry {
    (file, $path:expr) => { std::fs::write($path, b"keep this file").unwrap() };
    (directory, $path:expr) => {{
        std::fs::create_dir($path).unwrap();
        std::fs::write($path.join("marker"), b"keep this directory").unwrap();
    }};
    (dangling, $path:expr) => { std::os::unix::fs::symlink("missing.json", $path).unwrap() };
}

macro_rules! assert_entry {
    (file, $path:expr) => { assert_eq!(std::fs::read($path).unwrap(), b"keep this file") };
    (directory, $path:expr) => {{
        assert!(std::fs::symlink_metadata($path).unwrap().file_type().is_dir());
        assert_eq!(std::fs::read($path.join("marker")).unwrap(), b"keep this directory");
        assert_eq!(std::fs::read_dir($path).unwrap().count(), 1);
    }};
    (dangling, $path:expr) => {{
        assert!(std::fs::symlink_metadata($path).unwrap().file_type().is_symlink());
        assert_eq!(std::fs::read_link($path).unwrap(), std::path::Path::new("missing.json"));
    }};
}

macro_rules! job_test {
    ($kind:ident) => {
        #[test]
        fn export_job_fails_when_entry_appears_after_plan() {
            let s = Scratch::new();
            let c = s.coordinator(Arc::new(InlineRunner));
            let plan = exported_plan(&s, &c);
            let path = s.target.path().join("out.json");
            create_entry!($kind, &path);

            let id = job(&c.export_execute(&plan));
            assert_eq!(body(&c.job_status(&id))["jobState"], json!({"state":"failed","reason":"destination-exists"}));
            assert_eq!(s.sidecar(&id)["failedReason"], "destination-exists");
            no_commit(&s);
            assert_entry!($kind, &path);
        }
    };
}

macro_rules! entry_tests {
    ($case:ident, $kind:ident, $scope:expr $(, $job:ident)?) => {
        mod $case {
            use super::*;

            #[test]
            fn export_plan_denies_existing_entry() {
                let s = Scratch::new();
                let c = s.coordinator(Arc::new(InlineRunner));
                let path = s.target.path().join("out.json");
                create_entry!($kind, &path);

                assert_eq!(body(&c.export_plan(&s.bookmark(), "out.json", $scope)), &json!({"outcome":"denied","reason":"destination-exists"}));
                assert!(s.calls().is_empty());
                assert_entry!($kind, &path);
            }

            #[test]
            fn export_destination_denies_existing_entry() {
                let s = Scratch::new();
                let c = s.coordinator(Arc::new(InlineRunner));
                let path = s.target.path().join("out.json");
                create_entry!($kind, &path);

                assert_eq!(body(&c.export_destination(&s.bookmark(), "out.json")), &json!({"outcome":"denied","reason":"destination-exists"}));
                assert_entry!($kind, &path);
            }

            $(job_test!($job);)?
        }
    };
}

entry_tests!(file, file, "eligible-all", file);
entry_tests!(directory, directory, "eligible-all");
mod directory_before_scope {
    use super::*;

    #[test]
    fn export_plan_denies_existing_entry() {
        let s = Scratch::new();
        let c = s.coordinator(Arc::new(InlineRunner));
        let path = s.target.path().join("out.json");
        create_entry!(directory, &path);

        assert_eq!(body(&c.export_plan(&s.bookmark(), "out.json", "unknown")), &json!({"outcome":"denied","reason":"destination-exists"}));
        assert!(s.calls().is_empty());
        assert_entry!(directory, &path);
    }
}

#[cfg(unix)]
entry_tests!(dangling_symlink, dangling, "eligible-all", dangling);

mod free_name {
    use super::*;

    #[test]
    fn export_destination_selects_free_name() {
        let s = Scratch::new();
        let c = s.coordinator(Arc::new(InlineRunner));
        assert_eq!(body(&c.export_destination(&s.bookmark(), "out.json")), &json!({"outcome":"selected"}));
    }
}
