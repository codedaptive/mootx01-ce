use std::sync::atomic::AtomicBool;
use std::time::Duration;
use crate::protocol::{ClassifierLabel, ClassifierLoad, ClassifierRequest, GenerateRequest, WorkerRequest};
use crate::{now_millis, ClassificationRequest, ModelPackageDescriptor, RuntimeClassification, RuntimeFailure,
    RuntimeGeneration, RuntimeScore, StructuredGenerationRequest};
use super::{exchange_timeout, forget, MootAIBackend, MootAIModelChild, MootAIFailure};

impl MootAIModelChild {
    pub(super) fn backend(&self, descriptor: &ModelPackageDescriptor, judge_template_sha256: Option<&str>)
        -> Result<MootAIBackend, MootAIFailure> {
        let package_id = descriptor.package_id.clone();
        let mut st = self.lock();
        st.packages.insert(package_id.clone(), ClassifierLoad { descriptor: descriptor.clone(),
            judge_template_sha256: judge_template_sha256.map(String::from) });
        if !st.memory_owners.contains(&package_id) { st.memory_owners.push(package_id.clone()); }
        let never = AtomicBool::new(false);
        let (st, ready) = self.ready_child(st, &never);
        self.release(st);
        if let Err(failure) = ready.and_then(|_| self.ensure_loaded(&package_id, &never)) {
            let mut st = self.lock();
            forget(&mut st, &package_id);
            self.release(st);
            return Err(failure);
        }
        Ok(MootAIBackend { package_id, child: self.clone() })
    }

    pub(super) fn classify(&self, package_id: &str, request: &ClassificationRequest, cancelled: &AtomicBool)
        -> Result<RuntimeClassification, MootAIFailure> {
        if !self.read(|st| st.packages.contains_key(package_id)) {
            return Err(MootAIFailure::Runtime(RuntimeFailure::UnsupportedPackage));
        }
        let classify = ClassifierRequest { package_id: package_id.into(), text: request.text.clone(),
            labels: request.labels.iter().map(|label| ClassifierLabel { id: label.id.clone(), text: label.text.clone() }).collect(),
            multi_label: request.multi_label, task_recipe: request.task_recipe.clone(), limit: request.limit,
            deadline_unix_milliseconds: request.deadline_millis };
        let timeout = exchange_timeout(Some(request.deadline_millis), Duration::from_secs(60), now_millis());
        let (response, _) = self.exchange(Some(package_id), Some(package_id), timeout, true,
            &|id| WorkerRequest { classify: Some(classify.clone()), ..WorkerRequest::empty(id) }, cancelled)?;
        let output = response.classification.ok_or_else(||
            MootAIFailure::MalformedResponse("mootai answered a classification without one".into()))?;
        Ok(RuntimeClassification { request_id: request.request_id,
            scores: output.scores.into_iter().map(|score| RuntimeScore { label_id: score.label_id, value: score.value }).collect(),
            covered_labels: output.covered_labels, truncated: output.truncated })
    }

    pub(super) fn generate(&self, package_id: &str, request: &StructuredGenerationRequest, cancelled: &AtomicBool)
        -> Result<RuntimeGeneration, MootAIFailure> {
        if !self.read(|st| st.packages.contains_key(package_id)) {
            return Err(MootAIFailure::Runtime(RuntimeFailure::UnsupportedPackage));
        }
        let rendered_input = String::from_utf8(request.rendered_input.clone())
            .map_err(|_| MootAIFailure::Runtime(RuntimeFailure::InferenceFailed))?;
        let generate = GenerateRequest { package_id: package_id.into(), rendered_input,
            maximum_output_tokens: request.maximum_output_tokens, deadline_unix_milliseconds: request.deadline_millis };
        let timeout = exchange_timeout(Some(request.deadline_millis), Duration::from_secs(60), now_millis());
        let (response, _) = self.exchange(Some(package_id), Some(package_id), timeout, true,
            &|id| WorkerRequest { generate: Some(generate.clone()), ..WorkerRequest::empty(id) }, cancelled)?;
        let output = response.generation.ok_or_else(||
            MootAIFailure::MalformedResponse("mootai answered a generation without one".into()))?;
        Ok(RuntimeGeneration { bytes: output.text.into_bytes(), stop_reason: output.stop_reason,
            input_tokens: output.input_tokens, output_tokens: output.output_tokens })
    }
}
