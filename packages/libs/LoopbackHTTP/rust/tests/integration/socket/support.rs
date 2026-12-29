use std::sync::Mutex;

pub(crate) static PROCESS_STATE: Mutex<()> = Mutex::new(());

#[cfg(target_vendor = "apple")]
type Mode = u16;
#[cfg(target_os = "linux")]
type Mode = u32;

extern "C" {
    fn umask(mask: Mode) -> Mode;
}

pub(crate) struct ZeroUmask(Mode);

impl ZeroUmask {
    pub(crate) fn new() -> Self {
        // SAFETY: the caller serializes process-wide state changes.
        Self(unsafe { umask(0) })
    }
}

impl Drop for ZeroUmask {
    fn drop(&mut self) {
        // SAFETY: restores the mask while the process-state lock is held.
        unsafe { umask(self.0) };
    }
}
