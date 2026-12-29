//! `EstateHost::record_ort_library`: the ONNX Runtime step of `launch`.

use super::EstateHost;

impl EstateHost {
    /// Records the estate's `ort_library` setting as the process ONNX Runtime
    /// path. The launch probe sees the step here, beside the real call, so
    /// the launch-order test follows the call wherever `launch` makes it.
    pub(super) fn record_ort_library(&self, dir: Option<&std::path::Path>) {
        crate::runtime::configure_onnx_runtime_from_settings(dir);
        #[cfg(feature = "test-seams")]
        if let Some(probe) = &self.launch_probe {
            probe(&super::launch_step::LaunchStep::OrtLibraryRecorded);
        }
    }
}
