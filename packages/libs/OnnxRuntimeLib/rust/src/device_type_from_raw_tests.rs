// codechi:test zit
use ort::sys::OrtHardwareDeviceType::{
    OrtHardwareDeviceType_CPU as Cpu, OrtHardwareDeviceType_GPU as Gpu, OrtHardwareDeviceType_NPU as Npu,
};

use super::device_type_from_raw;
use crate::OnnxRuntimeError;

#[test]
fn device_type_from_raw_maps_the_three_known_values_and_refuses_the_rest() {
    let rows = [
        (0, Ok(Cpu)),
        (1, Ok(Gpu)),
        (2, Ok(Npu)),
        (3, Err(OnnxRuntimeError::UnknownHardwareDeviceType(3))),
        (-1, Err(OnnxRuntimeError::UnknownHardwareDeviceType(-1))),
    ];
    for (raw, expected) in rows {
        assert_eq!(device_type_from_raw(raw), expected, "raw {raw}");
    }
}
