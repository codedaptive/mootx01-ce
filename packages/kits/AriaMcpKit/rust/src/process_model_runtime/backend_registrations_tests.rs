// codechi:test rit
use super::backend_registrations;
use model_runtime_kit::ModelPackageDescriptor;

/// A descriptor carrying only what a registration's match reads: its
/// architecture and task kind.
#[allow(dead_code)]
fn descriptor(architecture:&str,task_kind:&str)->ModelPackageDescriptor {
    ModelPackageDescriptor {
        package_id:String::new(),checkpoint_revision:"v".into(),assets:Vec::new(),
        tokenizer_hash:String::new(),architecture:architecture.into(),precision:"none".into(),
        backend_abi:"v".into(),adapter_version:"v".into(),
        supported_task_kinds:[task_kind.into()].into(),languages:["en".into()].into(),
        input_limit:1,output_limit:1,installed_bytes:0,estimated_peak_bytes:1,
    }
}

#[test]
fn backend_registrations_match_each_kit_package_once() {
    #[allow(unused_mut)]
    let mut rows:Vec<(&str,&str,&str)>=Vec::new();
    #[cfg(feature="native-recall-compression")]
    rows.extend([("llmlingua2-mbert-onnx","compression","llmlingua2-onnx"),
        ("llmlingua2-xlmr-onnx","compression","llmlingua2-onnx")]);
    #[cfg(feature="native-classifier")]
    rows.push(("fdc-lattice-gliclass-onnx","classification","fdc-lattice-gliclass-onnx"));
    let registrations=backend_registrations();
    for (architecture,task_kind,name) in rows {
        let package=descriptor(architecture,task_kind);
        let matched:Vec<&str>=registrations.iter().filter(|registration|(registration.matches)(&package))
            .map(|registration|registration.name.as_str()).collect();
        assert_eq!(matched,vec![name],"{architecture} is matched by exactly the {name} registration");
    }
}

#[cfg(feature="native-recall-compression")]
#[test]
fn engine_notice_names_the_graph_and_says_retry_later() {
    let rows=[
        (".../ArcticEmbedS-r1_l32.onnx","Hardware fall back after plan build failure.",
            "the Neural Engine refused .../ArcticEmbedS-r1_l32.onnx (transient; retry later): Hardware fall back after plan build failure."),
        ("/models/llmlingua2/model.onnx","ANE compiler rejected the plan",
            "the Neural Engine refused /models/llmlingua2/model.onnx (transient; retry later): ANE compiler rejected the plan"),
        ("graph.onnx","",
            "the Neural Engine refused graph.onnx (transient; retry later): "),
    ];
    for (graph,evidence,expected) in rows {
        assert_eq!(super::engine_notice(std::path::Path::new(graph),evidence),expected,"row {graph}");
    }
}
