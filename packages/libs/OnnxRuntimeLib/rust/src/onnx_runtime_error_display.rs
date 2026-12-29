use crate::{ComputeUnit, OnnxRuntimeError};

impl std::fmt::Display for OnnxRuntimeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoLibraryPath => write!(f, "no ONNX Runtime library: set ort_library or ORT_DYLIB_PATH"),
            Self::LibraryNotFound(path) => write!(f, "ONNX Runtime library not found at {}", path.display()),
            Self::LibraryPathNotUtf8(path) => {
                write!(f, "ONNX Runtime library path is not valid UTF-8 at {}", path.display())
            }
            Self::AlreadyLoadedFrom { loaded, requested } => write!(
                f,
                "ONNX Runtime is loaded from {}; {} was requested",
                loaded.display(),
                requested.display()
            ),
            Self::LoadFailed(path) => write!(f, "ONNX Runtime refused the library at {}", path.display()),
            Self::NoProviderDevice { provider, unit } => write!(f, "no {} device for {provider}", device_name(*unit)),
            Self::NulInName(name) => write!(f, "NUL byte in {name:?}"),
            Self::NulInPath(path) => write!(f, "NUL in path {}", path.display()),
            Self::OrtStatus { message } => f.write_str(message),
            Self::NoEpDeviceAtIndex(index) => write!(f, "no ep device at index {index}"),
            Self::RuntimeNotLoaded => f.write_str("ONNX Runtime is not loaded: call initialize first"),
            Self::UnknownHardwareDeviceType(raw) => write!(f, "unknown hardware device type {raw}"),
            Self::CacheDirNotUtf8(path) => {
                write!(f, "model cache directory is not valid UTF-8 at {}", path.display())
            }
            Self::CacheDirNotCreated { path, message } => {
                write!(f, "model cache directory could not be created at {}: {message}", path.display())
            }
            Self::CacheDirRequired { unit } => {
                write!(f, "model cache directory is required for the {} rung", device_name(*unit))
            }
            Self::CacheDirNotListed { path, message } => {
                write!(f, "model cache directory could not be listed at {}: {message}", path.display())
            }
            Self::CacheDirNotRemoved { entries } => {
                let listed: Vec<String> =
                    entries.iter().map(|(path, message)| format!("{}: {message}", path.display())).collect();
                write!(f, "model cache entries could not be removed: {}", listed.join("; "))
            }
            Self::PlanFolderNotRead { path, message } => {
                write!(f, "model cache plan folder could not be read at {}: {message}", path.display())
            }
        }
    }
}

fn device_name(unit: ComputeUnit) -> &'static str {
    match unit {
        ComputeUnit::NeuralEngine => "NPU",
        ComputeUnit::Gpu => "GPU",
        ComputeUnit::Cpu => "CPU",
    }
}

#[cfg(test)]
#[path = "onnx_runtime_error_display_tests.rs"]
mod tests;
