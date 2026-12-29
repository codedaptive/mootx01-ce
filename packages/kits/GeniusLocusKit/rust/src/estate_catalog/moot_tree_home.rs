use std::cell::RefCell;
use std::path::PathBuf;

use super::EstateCatalog;

thread_local! {
    static INSTALL_TREE_HOME_OVERRIDE: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
}

impl EstateCatalog {
    #[cfg(any(test, feature = "test-seams"))]
    pub fn set_install_tree_home_override(home: Option<PathBuf>) {
        INSTALL_TREE_HOME_OVERRIDE.with(|cell| *cell.borrow_mut() = home);
    }

    #[cfg(unix)]
    pub(crate) fn install_tree_home() -> Option<PathBuf> {
        INSTALL_TREE_HOME_OVERRIDE.with(|cell| cell.borrow().clone()).or_else(|| {
            Self::pick_install_tree_home(
                std::env::var_os("HOME").as_deref(),
                std::env::var_os("APP_SANDBOX_CONTAINER_ID").is_some(),
                passwd_home(),
            )
        })
    }

    #[cfg(windows)]
    pub(crate) fn install_tree_home() -> Option<PathBuf> {
        INSTALL_TREE_HOME_OVERRIDE.with(|cell| cell.borrow().clone()).or_else(|| {
            Self::pick_install_tree_home(std::env::var_os("USERPROFILE").as_deref(), false, profile_directory())
        })
    }
}

#[cfg(unix)]
fn passwd_home() -> Option<PathBuf> {
    use std::ffi::CStr;
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    let suggested = unsafe { libc::sysconf(libc::_SC_GETPW_R_SIZE_MAX) };
    let mut buffer: Vec<libc::c_char> = vec![0; usize::try_from(suggested).ok().filter(|size| *size > 0).unwrap_or(1024)];
    loop {
        let mut entry: libc::passwd = unsafe { std::mem::zeroed() };
        let mut found: *mut libc::passwd = std::ptr::null_mut();
        let status = unsafe { libc::getpwuid_r(libc::getuid(), &mut entry, buffer.as_mut_ptr(), buffer.len(), &mut found) };
        match status {
            libc::ERANGE if buffer.len() < 1 << 20 => buffer.resize(buffer.len() * 2, 0),
            0 if !found.is_null() && !entry.pw_dir.is_null() => {
                let directory = unsafe { CStr::from_ptr(entry.pw_dir) };
                return Some(PathBuf::from(OsStr::from_bytes(directory.to_bytes())));
            }
            _ => return None,
        }
    }
}

#[cfg(windows)]
fn profile_directory() -> Option<PathBuf> {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::Foundation::HANDLE;
    use windows_sys::Win32::Security::TOKEN_QUERY;
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    use windows_sys::Win32::System::Threading::OpenProcessToken;

    let mut token: HANDLE = std::ptr::null_mut();
    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) } == 0 {
        return None;
    }
    let directory = token_profile_directory(token);
    unsafe { CloseHandle(token) };
    directory
}

#[cfg(windows)]
fn token_profile_directory(token: windows_sys::Win32::Foundation::HANDLE) -> Option<PathBuf> {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    use windows_sys::Win32::UI::Shell::GetUserProfileDirectoryW;

    let mut size: u32 = 0;
    unsafe { GetUserProfileDirectoryW(token, std::ptr::null_mut(), &mut size) };
    let mut buffer: Vec<u16> = vec![0; usize::try_from(size).ok().filter(|units| *units > 0)?];
    if unsafe { GetUserProfileDirectoryW(token, buffer.as_mut_ptr(), &mut size) } == 0 {
        return None;
    }
    let length = buffer.iter().position(|unit| *unit == 0).unwrap_or(buffer.len());
    Some(PathBuf::from(OsString::from_wide(&buffer[..length])))
}
