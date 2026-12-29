// codechi:test zit
use ort::sys::OrtHardwareDeviceType;

use super::select_ep_device;
use crate::ep_device_summary::EpDeviceSummary;

fn device(ep_name: &str, device_type: OrtHardwareDeviceType) -> EpDeviceSummary {
    EpDeviceSummary { ep_name: ep_name.to_string(), device_type }
}

#[test]
fn select_ep_device_finds_the_first_device_of_the_named_provider_and_type() {
    use OrtHardwareDeviceType::{OrtHardwareDeviceType_CPU as Cpu, OrtHardwareDeviceType_GPU as Gpu, OrtHardwareDeviceType_NPU as Npu};
    let rows: [(&str, Vec<EpDeviceSummary>, OrtHardwareDeviceType, Option<usize>); 4] = [
        (
            "openvino on cpu, gpu and npu",
            vec![
                device("OpenVINOExecutionProvider", Cpu),
                device("OpenVINOExecutionProvider", Gpu),
                device("OpenVINOExecutionProvider", Npu),
            ],
            Npu,
            Some(2),
        ),
        ("matching name on the wrong type", vec![device("OpenVINOExecutionProvider", Gpu)], Npu, None),
        (
            "another provider's npu first",
            vec![device("QNNExecutionProvider", Npu), device("OpenVINOExecutionProvider", Npu)],
            Npu,
            Some(1),
        ),
        ("no devices", vec![], Npu, None),
    ];
    for (label, devices, device_type, expected) in rows {
        assert_eq!(select_ep_device(&devices, "OpenVINOExecutionProvider", device_type), expected, "{label}");
    }
}
