use std::collections::BTreeMap;
use std::error::Error;
use std::path::Path;
use std::sync::{Arc, Mutex};
use model_runtime_kit::{
    is_package_path, lora_base_charge, lora_base_root_peak, lora_check_graph_inputs, lora_prefill_length,
    read_resident_step_layout, ResidentStepLayout,
    lora_zero_adapter, process_policy, read_lora_base_manifest, InstalledModelPackage, LoraAdapterCache,
    LoraBaseManifest, LoraGraphInput, ModelComputeUnit, ResidentBaseAsset, ResidentBaseLoadRecord,
    ResidentBaseStep, RuntimeFailure, ADVERTISED_MAXIMUM_INPUT,
};
use ort::{session::Session, tensor::TensorElementType, value::ValueType};
use uuid::Uuid;

#[path = "onnx_resident_base_run.rs"]
mod onnx_resident_base_run;

pub struct OnnxResidentBase {
    prefill: Mutex<Session>,
    decode: Mutex<Session>,
    extend: Option<Mutex<Session>>,
    base_manifest: LoraBaseManifest,
    step_layout: ResidentStepLayout,
    charge_bytes: i64,
    load_record: ResidentBaseLoadRecord,
    cache: Arc<LoraAdapterCache>,
}

impl OnnxResidentBase {
    pub fn load(dir: &Path, prefill: &str, decode: &str, extend: Option<&str>, token_input: &str,
        cache: Arc<LoraAdapterCache>, unit: ModelComputeUnit) -> Result<Self, Box<dyn Error + Send + Sync>> {
        let base_manifest = read_lora_base_manifest(dir)?;
        let mut steps = vec![(ResidentBaseStep::Prefill, prefill), (ResidentBaseStep::Decode, decode)];
        if let Some(path) = extend { steps.push((ResidentBaseStep::Extend, path)); }
        if steps.iter().any(|(_, path)| !is_package_path(path)) {
            return Err(RuntimeFailure::AssetMismatch.into());
        }
        let dir = dir.canonicalize()?;
        let installed = InstalledModelPackage::read(&dir)?;
        let mut assets = Vec::new();
        for (step, path) in steps {
            assets.push(ResidentBaseAsset {
                step, path: path.into(), function: None,
                files: installed.as_ref().map(|record| record.files_under(path)).unwrap_or_default(),
            });
        }
        let charge_bytes = lora_base_charge(lora_base_root_peak(&dir)?, installed.as_ref());
        onnx_runtime_lib::initialize(None)?;
        let open = |path: &str, step: ResidentBaseStep| {
            open_session(&dir.join(path), unit, &base_manifest, step, token_input)
        };
        let (prefill, prefill_graph, token_shape) = open(prefill, ResidentBaseStep::Prefill)?;
        let (decode, decode_graph, _) = open(decode, ResidentBaseStep::Decode)?;
        let mut graphs = vec![prefill_graph, decode_graph];
        let (extend, extend_shape) = match extend {
            Some(path) => {
                let (session, graph, shape) = open(path, ResidentBaseStep::Extend)?;
                graphs.push(graph);
                (Some(session), Some(shape))
            }
            None => (None, None),
        };
        let step_layout = read_resident_step_layout(&base_manifest, &graphs, true, extend_shape.as_deref())?;
        let zero = lora_zero_adapter(&base_manifest);
        let load_record = ResidentBaseLoadRecord {
            kv_max: step_layout.kv_max(),
            prefill_input_length: lora_prefill_length(&token_shape)?,
            bound_adapter_input_count: Self::feed(&zero, &base_manifest, Vec::new())?.len(),
            bound_adapter: zero.adapter_id,
            advertised_maximum_input: ADVERTISED_MAXIMUM_INPUT,
            assets,
            run_id: Uuid::new_v4(),
        };
        Ok(Self { prefill, decode, extend, base_manifest, step_layout, charge_bytes, load_record, cache })
    }
}

type StepSession = (Mutex<Session>, Vec<LoraGraphInput>, Vec<i64>);

fn open_session(model: &Path, unit: ModelComputeUnit, base: &LoraBaseManifest, step: ResidentBaseStep,
    token_input: &str) -> Result<StepSession, Box<dyn Error + Send + Sync>> {
    let default = onnx_runtime_lib::default_cache_dir();
    let cache_dir = crate::unit_cache_dir_from_default(unit, &default)?;
    let threads = process_policy::onnx_intra_op_threads().max(1);
    let opened = onnx_runtime_lib::open_rung_session(crate::rung_unit(unit), model, cache_dir, &BTreeMap::new(),
        |builder| builder.with_intra_threads(threads).and_then(|builder| builder.with_inter_threads(1)))?;
    let tensor = |name: &str, kind: &ValueType| {
        let (shape, is_float16) = match kind {
            ValueType::Tensor { ty, shape, .. } => (shape.to_vec(), *ty == TensorElementType::Float16),
            _ => (Vec::new(), false),
        };
        LoraGraphInput { name: name.to_owned(), shape, is_float16 }
    };
    let mut graph: Vec<_> = opened.session.inputs.iter()
        .map(|input| tensor(&input.name, &input.input_type)).collect();
    lora_check_graph_inputs(base, &graph, step.as_str())?;
    let token_shape = graph.iter().find(|input| input.name == token_input)
        .map(|input| input.shape.clone()).unwrap_or_default();
    graph.extend(opened.session.outputs.iter().map(|output| tensor(&output.name, &output.output_type)));
    Ok((Mutex::new(opened.session), graph, token_shape))
}
