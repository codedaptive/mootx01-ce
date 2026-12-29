// codechi:test zit
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use ort::sys::OrtHardwareDeviceType::{OrtHardwareDeviceType_CPU as Cpu, OrtHardwareDeviceType_NPU as Npu};

use super::append_plugin;
use crate::ep_device_summary::EpDeviceSummary;
use crate::test_setup::RecordingPluginRuntime;
use crate::win_ml_plugin::WinMlPlugin;
use crate::{ComputeUnit, OnnxRuntimeError};

const REGISTER: &str = "register OpenVINOExecutionProvider /plugins/onnxruntime_providers_openvino.dll";
const APPEND: &str = "append 1 {\"device_type\": \"NPU\"}";

#[test]
fn append_plugin_registers_once_then_appends_the_chosen_device() {
    let plugin = WinMlPlugin {
        name: "OpenVINOExecutionProvider",
        library_path: PathBuf::from("/plugins/onnxruntime_providers_openvino.dll"),
        unit: ComputeUnit::NeuralEngine,
        options: BTreeMap::from([("device_type".to_string(), "NPU".to_string())]),
    };
    let openvino = |device_type| EpDeviceSummary { ep_name: "OpenVINOExecutionProvider".to_string(), device_type };
    let refused = OnnxRuntimeError::OrtStatus { message: "register refused".to_string() };
    let no_npu = OnnxRuntimeError::NoProviderDevice {
        provider: "OpenVINOExecutionProvider".to_string(),
        unit: ComputeUnit::NeuralEngine,
    };
    let rows: [(&str, bool, Vec<EpDeviceSummary>, Option<&'static str>, Result<(), (OnnxRuntimeError, &str)>, Vec<&str>, bool); 4] = [
        ("first apply", false, vec![openvino(Cpu), openvino(Npu)], None, Ok(()), vec![REGISTER, APPEND], true),
        ("already registered", true, vec![openvino(Cpu), openvino(Npu)], None, Ok(()), vec![APPEND], true),
        (
            "register refused",
            false,
            vec![openvino(Cpu), openvino(Npu)],
            Some("register refused"),
            Err((refused, "register refused")),
            vec![REGISTER],
            false,
        ),
        (
            "no npu device",
            false,
            vec![openvino(Cpu)],
            None,
            Err((no_npu, "no NPU device for OpenVINOExecutionProvider")),
            vec![REGISTER],
            true,
        ),
    ];
    for (label, preregistered, devices, register_error, expected, log, registered_after) in rows {
        let mut runtime = RecordingPluginRuntime { devices, register_error, log: Vec::new() };
        let mut registered: BTreeSet<String> =
            preregistered.then(|| "OpenVINOExecutionProvider".to_string()).into_iter().collect();
        let result = append_plugin(&mut runtime, &mut registered, &plugin);
        let text = result.clone().map_err(|error| error.to_string());
        assert_eq!(result, expected.clone().map_err(|(error, _)| error), "{label}");
        assert_eq!(text, expected.map_err(|(_, text)| text.to_string()), "{label}");
        assert_eq!(runtime.log, log, "{label}");
        assert_eq!(registered.contains("OpenVINOExecutionProvider"), registered_after, "{label}");
    }
}
