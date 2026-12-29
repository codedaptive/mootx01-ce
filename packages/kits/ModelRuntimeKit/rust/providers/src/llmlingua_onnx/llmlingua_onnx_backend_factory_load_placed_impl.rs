use std::collections::BTreeMap;
use model_runtime_kit::process_policy::{self, LLMLINGUA_LOAD_LABEL};
use model_runtime_kit::ModelPlacements;
use onnx_runtime_lib::open_rung_session;
use super::*;

impl LLMLinguaOnnxBackendFactory {
    pub fn load_placed(&self, descriptor: &ModelPackageDescriptor)
        -> Result<(Box<dyn ModelRuntimeBackend>, LLMLinguaPlacement), RuntimeFailure> {
        let (special, vocabulary) = match descriptor.architecture.as_str() {
            "llmlingua2-mbert-onnx" => ((101,102,0), 119_647),
            "llmlingua2-xlmr-onnx" => ((0,2,1), 250_102),
            _ => return Err(RuntimeFailure::UnsupportedPackage),
        };
        let Some(form) = Form::parse(&descriptor.precision) else { return Err(RuntimeFailure::UnsupportedPackage); };
        if descriptor.backend_abi != "onnx-llmlingua2-token-scores-v2" || !descriptor.supported_task_kinds.contains("token-scoring")
            || !descriptor.supported_task_kinds.contains("structured-generation") {
            return Err(RuntimeFailure::UnsupportedPackage);
        }
        descriptor.validate_assets()?;
        let models: Vec<_> = descriptor.assets.iter().filter(|a| a.name.ends_with(".onnx")).collect();
        if models.len() != 1 { return Err(RuntimeFailure::AssetMismatch); }
        self.initialize()?;
        let model_path = PathBuf::from(&models[0].path);
        let preferred = preferred_unit(form);
        let default = onnx_runtime_lib::default_cache_dir();
        let walked = model_runtime_kit::walk_under_rule(LLMLINGUA_LOAD_LABEL, Some(&descriptor.package_id), preferred,
            &[], ModelPlacements::shared(),
            process_policy::engine_refusal_rule(), process_policy::engine_refused_in_process, process_policy::note_engine_refusal,
            |unit| crate::onnx_compiled_entry_from_default(unit, &default, &model_path),
            |unit| {
            let cache = placed_cache(unit, &default)?;
            let started = Instant::now();
            placed_rung(unit, cfg!(target_os = "macos"), cache, &model_path,
                |cache| open_rung_session(crate::rung_unit(unit), &model_path, cache, &BTreeMap::new(),
                    |b| b.with_intra_threads(self.intra_threads.max(1)).and_then(|b| b.with_inter_threads(1)))
                    .map(|opened| opened.session),
                |cache| self.engine_check.as_ref().and_then(|check| check(started, cache, &model_path)),
                onnx_runtime_lib::remove_cached_graph)
        });
        let (session, placement) = match walked {
            Ok((session, placement)) => (session, LLMLinguaPlacement { requested_unit: placement.requested_unit.as_str(),
                unit: placement.unit.as_str(), fallback_reason: placement.fallback_reason }),
            Err(failure) => return Err(model_runtime_kit::runtime_failure_for_walk(failure, |_| RuntimeFailure::InferenceFailed)),
        };
        if form == Form::Int8 {
            // Export writes this metadata only after verifying quantized graph ops.
            let precision = session.metadata().and_then(|m| m.custom("moot.precision"))
                .map_err(|_| RuntimeFailure::AssetMismatch)?;
            if precision.as_deref() != Some(PRECISION_INT8) { return Err(RuntimeFailure::AssetMismatch); }
        }
        let names = input_names(&session, form)?;
        let output = match form {
            Form::Int8 => if session.outputs.iter().any(|o|o.name=="logits") { "logits".to_string() }
                else if session.outputs.len()==1 {session.outputs[0].name.clone()}
                else { return Err(RuntimeFailure::UnsupportedPackage); },
            Form::Fp16 => if session.outputs.iter().any(|o|o.name=="keep_logit") { "keep_logit".to_string() }
                else { return Err(RuntimeFailure::UnsupportedPackage); },
        };
        Ok((Box::new(LLMLinguaOnnxBackend {session:Some(session), names, output, special, vocabulary, form}), placement))
    }
}

/// The session's input names, in its order, when every input is one `form`
/// accepts, of its element type and a [1, 512] shape (either dimension may be
/// dynamic), and every input the form requires is present; else
/// `UnsupportedPackage`. Int8 takes int64 `input_ids`, `attention_mask` and an
/// optional `token_type_ids`. Fp16 takes exactly `FP16_INPUTS`, all float16:
/// the Neural Engine refuses int32 inputs, so the ids arrive as float16-exact
/// base-64 digit planes beside the mask.
fn input_names(session: &Session, form: Form) -> Result<Vec<String>, RuntimeFailure> {
    let (accepted, required, element): (&[&str], &[&str], _) = match form {
        Form::Int8 => (&["input_ids", "attention_mask", "token_type_ids"], &["input_ids", "attention_mask"], TensorElementType::Int64),
        Form::Fp16 => (&FP16_INPUTS, &FP16_INPUTS, TensorElementType::Float16),
    };
    let fits = |shape: &[i64]| shape.len()==2 && (shape[0]==1 || shape[0]==-1) && (shape[1]==WINDOW as i64 || shape[1]==-1);
    let mut names = Vec::new();
    for input in &session.inputs {
        let typed = matches!(&input.input_type, ValueType::Tensor {ty, shape, ..} if *ty == element && fits(shape));
        if !typed || !accepted.contains(&input.name.as_str()) { return Err(RuntimeFailure::UnsupportedPackage); }
        names.push(input.name.clone());
    }
    if !required.iter().all(|r| names.iter().any(|n| n == r)) { return Err(RuntimeFailure::UnsupportedPackage); }
    Ok(names)
}
