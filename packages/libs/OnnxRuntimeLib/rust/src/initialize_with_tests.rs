use std::cell::RefCell;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use super::{environment_library_path, initialize_with};
use crate::runtime_state::RuntimeState;
use crate::test_setup::{resolve_to_canonical, RecordingBuilder};
use crate::OnnxRuntimeError;

#[test]
fn initialize_with_sets_telemetry_off_variable_then_commits_through_telemetry_off() {
    let write: &[&str] = &[
        "read_var(ORT_DISABLE_TELEMETRY)", "set_var(ORT_DISABLE_TELEMETRY=1)",
        "make_builder", "with_telemetry(false)", "commit",
    ];
    for (value, expected) in [
        (Some("1"), &["read_var(ORT_DISABLE_TELEMETRY)", "make_builder", "with_telemetry(false)", "commit"][..]),
        (None, write),
        (Some("0"), write),
        (Some(""), write),
    ] {
        let canonical = PathBuf::from("/opt/onnx/libonnxruntime.dylib");
        let log = Rc::new(RefCell::new(Vec::new()));
        let mut received = None;
        let mut state = RuntimeState::default();
        let result = initialize_with(
            &mut state,
            Some(Path::new("/requested/libonnxruntime.dylib")),
            resolve_to_canonical,
            |key| {
                log.borrow_mut().push(format!("read_var({key})"));
                value.map(OsString::from)
            },
            |key, value| log.borrow_mut().push(format!("set_var({key}={value})")),
            |library| {
                log.borrow_mut().push("make_builder".to_string());
                received = Some(library.to_string());
                RecordingBuilder { log: Rc::clone(&log) }
            },
        );
        assert_eq!(log.borrow().as_slice(), expected, "row {value:?}");
        assert_eq!(result, Ok(canonical.clone()), "row {value:?}");
        assert_eq!(state.loaded, Some(canonical), "row {value:?}");
        assert_eq!(received.as_deref(), Some("/opt/onnx/libonnxruntime.dylib"), "row {value:?}");
        assert_eq!(state.refused, None, "row {value:?}");
    }
}

#[test]
fn initialize_with_early_returns_do_not_read_or_set_environment_or_make_builder() {
    let canonical = PathBuf::from("/opt/onnx/libonnxruntime.dylib");
    let requested = Path::new("/requested/libonnxruntime.dylib");
    let first = PathBuf::from("/opt/onnx/first.dylib");
    let rows = [
        (
            "loaded with no path",
            RuntimeState { loaded: Some(first.clone()), ..Default::default() },
            None,
            true,
            Ok(first.clone()),
        ),
        (
            "remembered refusal",
            RuntimeState { refused: Some(first.clone()), ..Default::default() },
            Some(requested),
            true,
            Err(OnnxRuntimeError::LoadFailed(first.clone())),
        ),
        (
            "same canonical path",
            RuntimeState { loaded: Some(canonical.clone()), ..Default::default() },
            Some(requested),
            true,
            Ok(canonical.clone()),
        ),
        (
            "different canonical path",
            RuntimeState { loaded: Some(first.clone()), ..Default::default() },
            Some(requested),
            true,
            Err(OnnxRuntimeError::AlreadyLoadedFrom { loaded: first, requested: canonical }),
        ),
        (
            "library not found",
            RuntimeState::default(),
            Some(requested),
            false,
            Err(OnnxRuntimeError::LibraryNotFound(PathBuf::from("/requested/libonnxruntime.dylib"))),
        ),
    ];
    for (name, mut state, path, resolves, expected) in rows {
        let log = Rc::new(RefCell::new(Vec::new()));
        let result = initialize_with(
            &mut state,
            path,
            |path| if resolves { resolve_to_canonical(path) } else { None },
            |key| {
                log.borrow_mut().push(format!("read_var({key})"));
                None
            },
            |key, value| log.borrow_mut().push(format!("set_var({key}={value})")),
            |_| {
                log.borrow_mut().push("make_builder".to_string());
                RecordingBuilder { log: Rc::clone(&log) }
            },
        );
        assert_eq!(result, expected, "row {name}");
        assert!(log.borrow().is_empty(), "row {name}: {:?}", *log.borrow());
    }
}

#[test]
fn initialize_with_remembers_a_loader_panic_as_refused() {
    let canonical = PathBuf::from("/opt/onnx/libonnxruntime.dylib");
    let mut state = RuntimeState::default();
    let result = initialize_with(
        &mut state,
        Some(Path::new("/requested/libonnxruntime.dylib")),
        resolve_to_canonical,
        |_| None,
        |_, _| {},
        |_| -> RecordingBuilder { panic!("loader panicked") },
    );
    assert_eq!(result, Err(OnnxRuntimeError::LoadFailed(canonical.clone())));
    assert_eq!(state.refused, Some(canonical));
    assert_eq!(state.loaded, None);
}

#[test]
fn environment_library_path_treats_empty_as_unset() {
    let rows: [(&str, Option<OsString>, Option<PathBuf>); 3] = [
        ("unset", None, None),
        ("empty", Some(OsString::from("")), None),
        (
            "set",
            Some(OsString::from("/opt/onnx/libonnxruntime.dylib")),
            Some(PathBuf::from("/opt/onnx/libonnxruntime.dylib")),
        ),
    ];
    for (name, value, expected) in rows {
        assert_eq!(environment_library_path(value), expected, "row {name}");
    }
}
