// codechi:test zit
use std::path::PathBuf;

use crate::{ComputeUnit, OnnxRuntimeError};

#[test]
fn library_owned_failures_display_their_texts() {
    let provider = |unit| OnnxRuntimeError::NoProviderDevice { provider: "OpenVINOExecutionProvider".to_string(), unit };
    let rows = [
        (provider(ComputeUnit::NeuralEngine), "no NPU device for OpenVINOExecutionProvider"),
        (provider(ComputeUnit::Gpu), "no GPU device for OpenVINOExecutionProvider"),
        (provider(ComputeUnit::Cpu), "no CPU device for OpenVINOExecutionProvider"),
        (OnnxRuntimeError::NulInName("a\0b".to_string()), "NUL byte in \"a\\0b\""),
        (OnnxRuntimeError::NulInPath(PathBuf::from("/a/b.dll")), "NUL in path /a/b.dll"),
        (OnnxRuntimeError::OrtStatus { message: "register refused".to_string() }, "register refused"),
        (OnnxRuntimeError::NoEpDeviceAtIndex(3), "no ep device at index 3"),
        (OnnxRuntimeError::RuntimeNotLoaded, "ONNX Runtime is not loaded: call initialize first"),
        (OnnxRuntimeError::UnknownHardwareDeviceType(7), "unknown hardware device type 7"),
        (
            OnnxRuntimeError::CacheDirNotUtf8(PathBuf::from("/cache/models")),
            "model cache directory is not valid UTF-8 at /cache/models",
        ),
        (
            OnnxRuntimeError::CacheDirNotCreated {
                path: PathBuf::from("/cache/models"),
                message: "permission denied".to_string(),
            },
            "model cache directory could not be created at /cache/models: permission denied",
        ),
        (
            OnnxRuntimeError::CacheDirRequired { unit: ComputeUnit::Gpu },
            "model cache directory is required for the GPU rung",
        ),
        (
            OnnxRuntimeError::CacheDirRequired { unit: ComputeUnit::NeuralEngine },
            "model cache directory is required for the NPU rung",
        ),
        (
            OnnxRuntimeError::CacheDirNotListed {
                path: PathBuf::from("/cache/models"),
                message: "permission denied".to_string(),
            },
            "model cache directory could not be listed at /cache/models: permission denied",
        ),
        (
            OnnxRuntimeError::CacheDirNotRemoved {
                entries: vec![
                    (PathBuf::from("/cache/models/111"), "permission denied".to_string()),
                    (PathBuf::from("/cache/models/222"), "busy".to_string()),
                ],
            },
            "model cache entries could not be removed: /cache/models/111: permission denied; /cache/models/222: busy",
        ),
        (
            OnnxRuntimeError::PlanFolderNotRead {
                path: PathBuf::from("/cache/models/123"),
                message: "permission denied".to_string(),
            },
            "model cache plan folder could not be read at /cache/models/123: permission denied",
        ),
    ];
    for (error, expected) in rows {
        assert_eq!(error.to_string(), expected, "{error:?}");
    }
}

// The non-UTF-8 refusal names the path in its display text.
#[test]
fn not_utf8_text_names_the_path() {
    assert_eq!(
        OnnxRuntimeError::LibraryPathNotUtf8(PathBuf::from("/a/libonnxruntime.so")).to_string(),
        "ONNX Runtime library path is not valid UTF-8 at /a/libonnxruntime.so"
    );
}

#[test]
fn errors_name_the_path() {
    let text = OnnxRuntimeError::AlreadyLoadedFrom {
        loaded: PathBuf::from("/a/libonnxruntime.so"),
        requested: PathBuf::from("/b/libonnxruntime.so"),
    }
    .to_string();
    assert_eq!(text, "ONNX Runtime is loaded from /a/libonnxruntime.so; /b/libonnxruntime.so was requested");
    assert_eq!(OnnxRuntimeError::NoLibraryPath.to_string(), "no ONNX Runtime library: set ort_library or ORT_DYLIB_PATH");
}

#[test]
fn not_found_and_refused_texts_name_the_path() {
    assert_eq!(
        OnnxRuntimeError::LibraryNotFound(PathBuf::from("/a/libonnxruntime.so")).to_string(),
        "ONNX Runtime library not found at /a/libonnxruntime.so"
    );
    assert_eq!(
        OnnxRuntimeError::LoadFailed(PathBuf::from("/a/libonnxruntime.so")).to_string(),
        "ONNX Runtime refused the library at /a/libonnxruntime.so"
    );
}
