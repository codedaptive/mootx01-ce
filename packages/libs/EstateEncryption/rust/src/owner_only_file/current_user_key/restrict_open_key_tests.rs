// codechi:test zut
// Ordered owner-only restriction decisions for one opened registry key.
use std::cell::{Cell, RefCell};
use std::io::{self, ErrorKind};

use super::open_key_security::OpenKeySecurity;
use super::restrict_open_key::restrict_open_key;

struct FakeKey {
    link: Cell<Result<bool, i32>>,
    owner: Cell<Result<bool, i32>>,
    restriction: Cell<Result<(), i32>>,
    calls: RefCell<Vec<&'static str>>,
}

impl FakeKey {
    fn new(link: Result<bool, i32>, owner: Result<bool, i32>, restriction: Result<(), i32>) -> Self {
        Self {
            link: Cell::new(link),
            owner: Cell::new(owner),
            restriction: Cell::new(restriction),
            calls: RefCell::new(Vec::new()),
        }
    }
}

impl OpenKeySecurity for FakeKey {
    fn is_link(&self) -> io::Result<bool> {
        self.calls.borrow_mut().push("is_link");
        self.link.get().map_err(io::Error::from_raw_os_error)
    }

    fn owner_is_current_user(&self) -> io::Result<bool> {
        self.calls.borrow_mut().push("owner_is_current_user");
        self.owner.get().map_err(io::Error::from_raw_os_error)
    }

    fn set_owner_only(&self) -> io::Result<()> {
        self.calls.borrow_mut().push("set_owner_only");
        self.restriction.get().map_err(io::Error::from_raw_os_error)
    }
}

#[test]
fn link_is_rejected_before_owner_or_restriction() {
    let key = FakeKey::new(Ok(true), Ok(false), Ok(()));
    let error = restrict_open_key(&key, r"Software\MOOTx01\InstallKeyBackup").unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Other);
    assert_eq!(
        error.to_string(),
        r"owner-only access list: HKEY_CURRENT_USER\Software\MOOTx01\InstallKeyBackup is a registry link"
    );
    assert_eq!(*key.calls.borrow(), ["is_link"]);
}

#[test]
fn other_owner_is_rejected_before_restriction() {
    let key = FakeKey::new(Ok(false), Ok(false), Ok(()));
    let error = restrict_open_key(&key, r"Software\MOOTx01\InstallKeyBackup").unwrap_err();
    assert_eq!(error.kind(), ErrorKind::PermissionDenied);
    assert_eq!(
        error.to_string(),
        r"owner-only access list: HKEY_CURRENT_USER\Software\MOOTx01\InstallKeyBackup belongs to another account"
    );
    assert_eq!(*key.calls.borrow(), ["is_link", "owner_is_current_user"]);
}

#[test]
fn current_user_key_is_restricted_once_after_both_checks() {
    let key = FakeKey::new(Ok(false), Ok(true), Ok(()));
    assert!(restrict_open_key(&key, r"Software\MOOTx01\InstallKeyBackup").is_ok());
    assert_eq!(
        *key.calls.borrow(),
        ["is_link", "owner_is_current_user", "set_owner_only"]
    );
}

#[test]
fn restriction_error_is_returned_unchanged() {
    let key = FakeKey::new(Ok(false), Ok(true), Err(5));
    let error = restrict_open_key(&key, r"Software\MOOTx01\InstallKeyBackup").unwrap_err();
    assert_eq!(error.kind(), io::Error::from_raw_os_error(5).kind());
    assert_eq!(error.raw_os_error(), Some(5));
    assert_eq!(
        *key.calls.borrow(),
        ["is_link", "owner_is_current_user", "set_owner_only"]
    );
}

#[test]
fn link_check_error_is_returned_without_later_calls() {
    let key = FakeKey::new(Err(5), Ok(true), Ok(()));
    let error = restrict_open_key(&key, r"Software\MOOTx01\InstallKeyBackup").unwrap_err();
    assert_eq!(error.kind(), io::Error::from_raw_os_error(5).kind());
    assert_eq!(error.raw_os_error(), Some(5));
    assert_eq!(*key.calls.borrow(), ["is_link"]);
}

#[test]
fn owner_check_error_is_returned_without_restriction() {
    let key = FakeKey::new(Ok(false), Err(5), Ok(()));
    let error = restrict_open_key(&key, r"Software\MOOTx01\InstallKeyBackup").unwrap_err();
    assert_eq!(error.kind(), io::Error::from_raw_os_error(5).kind());
    assert_eq!(error.raw_os_error(), Some(5));
    assert_eq!(*key.calls.borrow(), ["is_link", "owner_is_current_user"]);
}

#[test]
fn error_message_preserves_subkey_verbatim() {
    let key = FakeKey::new(Ok(true), Ok(true), Ok(()));
    let error = restrict_open_key(&key, r"Mixed Case\\Odd\").unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Other);
    assert_eq!(
        error.to_string(),
        r"owner-only access list: HKEY_CURRENT_USER\Mixed Case\\Odd\ is a registry link"
    );
    assert_eq!(*key.calls.borrow(), ["is_link"]);
}
