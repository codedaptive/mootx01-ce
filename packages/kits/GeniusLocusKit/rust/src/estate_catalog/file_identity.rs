// FileIdentity: a file's volume and object identifier, and the Windows
// identity query. The query holds this module's one unsafe call: stable std
// does not expose the full Windows file ID.

#[cfg(windows)]
use std::fs;
#[cfg(windows)]
use std::path::Path;

/// A file's volume/device and object identifier: Unix uses its inode number,
/// Windows its full 128-bit file ID. Equal pairs identify the same file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(not(any(unix, windows)), allow(dead_code))]
pub(super) struct FileIdentity {
    pub(super) device: u64,
    pub(super) inode: u128,
}

#[cfg(any(windows, test))]
impl FileIdentity {
    /// Preserve the opaque Windows ID bytes losslessly, not a truncated index
    /// or a hash. The byte order only supplies a reversible representation.
    pub(super) fn from_windows(volume: u64, identifier: [u8; 16]) -> Self {
        Self { device: volume, inode: u128::from_le_bytes(identifier) }
    }
}

/// Query a handle's (final link not followed) full volume/file ID using the system API rather
/// than nightly-only std metadata methods or an external crate. The returned
/// File owns the handle; the caller retains it until comparison completes.
#[cfg(windows)]
pub(super) fn windows_file_identity(path: &Path) -> Option<(FileIdentity, fs::File)> {
    use std::os::windows::{fs::OpenOptionsExt, io::AsRawHandle};
    // winbase.h: BACKUP_SEMANTICS is required for directory handles;
    // OPEN_REPARSE_POINT opens a final link itself, including a dangling one.
    const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
    const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
    // FILE_INFO_BY_HANDLE_CLASS::FileIdInfo requests FILE_ID_INFO. Unsupported
    // filesystems/OS versions fail the query and keep the exact fallback.
    const FILE_ID_INFO_CLASS: i32 = 18;
    #[repr(C)]
    struct FileIdInfo {
        volume_serial_number: u64,
        file_id: [u8; 16],
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetFileInformationByHandleEx(file: *mut std::ffi::c_void, class: i32, info: *mut std::ffi::c_void, size: u32) -> i32;
    }
    // Zero desired access permits metadata queries without reading content;
    // no create/write option, POSIX lookup override or privilege is requested.
    let file = fs::OpenOptions::new()
        .access_mode(0)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)
        .ok()?;
    let mut info = FileIdInfo { volume_serial_number: 0, file_id: [0; 16] };
    let size = u32::try_from(std::mem::size_of_val(&info)).ok()?;
    // SAFETY: system ABI uses HANDLE, a 32-bit enum/DWORD and BOOL. repr(C)
    // matches FILE_ID_INFO (ULONGLONG plus 16 bytes). The writable initialized
    // buffer and borrowed live File handle outlive this synchronous call;
    // only File closes the handle. Failed queries never supply an identity.
    let result = unsafe {
        GetFileInformationByHandleEx(file.as_raw_handle(), FILE_ID_INFO_CLASS, std::ptr::addr_of_mut!(info).cast(), size)
    };
    if result == 0 {
        return None;
    }
    Some((FileIdentity::from_windows(info.volume_serial_number, info.file_id), file))
}
