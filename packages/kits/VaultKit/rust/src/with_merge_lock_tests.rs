// codechi:test zit
use crate::merge_lock_api::MergeLockApi;
use crate::with_merge_lock::with_merge_lock;
use crate::VaultKitError;
use std::cell::RefCell;
use std::io;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;
use std::rc::Rc;

type Events = Rc<RefCell<Vec<&'static str>>>;

#[derive(Default)]
struct FakeApi {
    events: Events,
    open_error: Option<&'static str>,
    link_error: Option<&'static str>,
    linked: bool,
    lock_error: Option<&'static str>,
}

struct Handle(Events);

impl Drop for Handle {
    fn drop(&mut self) {
        self.0.borrow_mut().push("close");
    }
}

impl MergeLockApi for FakeApi {
    type Handle = Handle;

    fn open(&self, _path: &Path) -> io::Result<Handle> {
        self.events.borrow_mut().push("open");
        match self.open_error {
            Some(detail) => Err(io::Error::new(io::ErrorKind::Other, detail)),
            None => Ok(Handle(Rc::clone(&self.events))),
        }
    }

    fn is_link(&self, _handle: &Handle) -> io::Result<bool> {
        self.events.borrow_mut().push("is_link");
        match self.link_error {
            Some(detail) => Err(io::Error::new(io::ErrorKind::Other, detail)),
            None => Ok(self.linked),
        }
    }

    fn lock(&self, _handle: &Handle) -> io::Result<()> {
        if let Some(detail) = self.lock_error {
            return Err(io::Error::new(io::ErrorKind::Other, detail));
        }
        self.events.borrow_mut().push("lock");
        Ok(())
    }

    fn unlock(&self, _handle: &Handle) {
        self.events.borrow_mut().push("unlock");
    }
}

fn assert_adapter_error<T: std::fmt::Debug>(result: Result<T, VaultKitError>, expected: &str) {
    match result {
        Err(VaultKitError::AdapterError(message)) => assert_eq!(message, expected),
        other => panic!("expected AdapterError, got {other:?}"),
    }
}

#[test]
fn linked_lock_is_refused_before_lock_or_body() {
    let api = FakeApi { linked: true, ..Default::default() };
    let result = with_merge_lock(&api, Path::new("manifest.lock"), || {
        api.events.borrow_mut().push("body");
        Ok(42)
    });
    assert_adapter_error(result, "Cannot open the export manifest lock: Too many levels of symbolic links");
    assert_eq!(*api.events.borrow(), ["open", "is_link", "close"]);
}

#[test]
fn successful_body_runs_locked_and_returns_its_value() {
    let api = FakeApi::default();
    let result = with_merge_lock(&api, Path::new("manifest.lock"), || {
        api.events.borrow_mut().push("body");
        Ok(42)
    });
    assert!(matches!(result, Ok(42)), "unexpected result: {result:?}");
    assert_eq!(*api.events.borrow(), ["open", "is_link", "lock", "body", "unlock", "close"]);
}

#[test]
fn body_error_is_returned_after_unlock_and_close() {
    let api = FakeApi::default();
    let result = with_merge_lock(&api, Path::new("manifest.lock"), || {
        api.events.borrow_mut().push("body");
        Err::<(), _>(VaultKitError::AdapterError("write failed".to_owned()))
    });
    assert_adapter_error(result, "write failed");
    assert_eq!(*api.events.borrow(), ["open", "is_link", "lock", "body", "unlock", "close"]);
}

#[test]
fn lock_failure_closes_without_running_body_or_unlocking() {
    let api = FakeApi { lock_error: Some("busy"), ..Default::default() };
    let result = with_merge_lock(&api, Path::new("manifest.lock"), || {
        api.events.borrow_mut().push("body");
        Ok(())
    });
    assert_adapter_error(result, "Cannot lock the export manifest: busy");
    assert_eq!(*api.events.borrow(), ["open", "is_link", "close"]);
}

#[test]
fn open_failure_returns_open_error_without_a_handle() {
    let api = FakeApi { open_error: Some("denied"), ..Default::default() };
    let result = with_merge_lock(&api, Path::new("manifest.lock"), || {
        api.events.borrow_mut().push("body");
        Ok(())
    });
    assert_adapter_error(result, "Cannot open the export manifest lock: denied");
    assert_eq!(*api.events.borrow(), ["open"]);
}

#[test]
fn link_check_failure_closes_without_locking_or_running_body() {
    let api = FakeApi { link_error: Some("gone"), ..Default::default() };
    let result = with_merge_lock(&api, Path::new("manifest.lock"), || {
        api.events.borrow_mut().push("body");
        Ok(())
    });
    assert_adapter_error(result, "Cannot open the export manifest lock: gone");
    assert_eq!(*api.events.borrow(), ["open", "is_link", "close"]);
}

#[test]
fn panicking_body_unlocks_before_handle_closes() {
    let api = FakeApi::default();
    let result = catch_unwind(AssertUnwindSafe(|| {
        with_merge_lock(&api, Path::new("manifest.lock"), || -> Result<(), VaultKitError> {
            api.events.borrow_mut().push("body");
            panic!("write panicked");
        })
    }));
    assert!(result.is_err());
    assert_eq!(*api.events.borrow(), ["open", "is_link", "lock", "body", "unlock", "close"]);
}
