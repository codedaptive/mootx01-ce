use model_runtime_kit::BackendRegistration;

pub fn backend_registrations() -> Vec<BackendRegistration> {
    #[allow(unused_mut)]
    let mut registrations = Vec::new();
    #[cfg(feature="native-classifier")]
    registrations.push(lattice_lib_providers::onnx_lattice_classifier_registration());
    #[cfg(feature="native-recall-compression")]
    registrations.push(model_runtime_kit_providers::llmlingua_host_registration(Some(engine_check())));
    registrations
}

#[cfg(feature="native-recall-compression")]
fn engine_check() -> model_runtime_kit_providers::EngineCheck {
    std::sync::Arc::new(|started:std::time::Instant,_cache:&std::path::Path,graph:&std::path::Path| {
        let evidence=corpus_kit_providers::engine_refusal::refusal_since(started)?;
        Some(engine_notice(graph,&evidence))
    })
}

#[cfg(feature="native-recall-compression")]
fn engine_notice(graph:&std::path::Path,evidence:&str)->String {
    format!("the Neural Engine refused {} (transient; retry later): {evidence}",graph.display())
}

#[cfg(test)]
#[path="backend_registrations_tests.rs"]
mod tests;
