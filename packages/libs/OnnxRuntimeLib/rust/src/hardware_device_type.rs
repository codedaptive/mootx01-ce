use ort::sys::OrtHardwareDeviceType;

use crate::ComputeUnit;

impl ComputeUnit {
    pub(crate) fn hardware_device_type(&self) -> OrtHardwareDeviceType {
        match self {
            ComputeUnit::NeuralEngine => OrtHardwareDeviceType::OrtHardwareDeviceType_NPU,
            ComputeUnit::Gpu => OrtHardwareDeviceType::OrtHardwareDeviceType_GPU,
            ComputeUnit::Cpu => OrtHardwareDeviceType::OrtHardwareDeviceType_CPU,
        }
    }
}
