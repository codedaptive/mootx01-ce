#[cfg(windows)]
pub const LIBRARY_FILE_NAME: &str = "onnxruntime.dll";
#[cfg(not(windows))]
pub const LIBRARY_FILE_NAME: &str = "libonnxruntime.so";
