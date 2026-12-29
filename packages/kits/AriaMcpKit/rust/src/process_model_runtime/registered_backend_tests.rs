// codechi:test rit
use model_runtime_kit::{ModelPackageDescriptor,RuntimeFailure};
use super::registered_backend;

fn descriptor(architecture:&str)->ModelPackageDescriptor {
    let mut descriptor=ModelPackageDescriptor {
        package_id:String::new(),checkpoint_revision:"v".into(),assets:Vec::new(),
        tokenizer_hash:String::new(),architecture:architecture.into(),precision:"fp16".into(),
        backend_abi:"stub-v1".into(),adapter_version:"v".into(),
        supported_task_kinds:["compression".into()].into(),languages:["en".into()].into(),
        input_limit:1,output_limit:1,installed_bytes:0,estimated_peak_bytes:1,
    };
    descriptor.package_id=descriptor.derived_package_id().unwrap();
    descriptor
}

#[cfg(feature="native-recall-compression")]
#[test]
fn in_process_load_of_llmlingua_reaches_the_registration_loader() {
    for architecture in ["llmlingua2-mbert-onnx","llmlingua2-xlmr-onnx"] {
        let package=descriptor(architecture);
        assert_eq!(registered_backend(&package).map(|result|result.map(|_|())),
            Some(Err(RuntimeFailure::AssetMismatch)),"{architecture}: registered_backend");
        assert_eq!(super::super::product_backend(&package).map(|_|()),
            Err(RuntimeFailure::AssetMismatch),"{architecture}: product_backend");
    }
}

#[cfg(feature="native-classifier")]
#[test]
fn in_process_load_of_the_lattice_classifier_reaches_the_registration_loader() {
    let classifier=|architecture:&str| {
        let mut package=descriptor(architecture);
        package.supported_task_kinds=["classification".into()].into();
        package.package_id=package.derived_package_id().unwrap();
        package
    };
    let package=classifier("fdc-lattice-gliclass-onnx");
    let registered=registered_backend(&package).map(|result|result.map(|_|()).err());
    assert_eq!(registered,Some(Some(RuntimeFailure::AssetMismatch)),"onnx lattice: registered_backend");
    assert_eq!(Some(super::super::product_backend(&package).map(|_|()).err()),registered,"onnx lattice: product_backend");
    let candle=classifier("fdc-lattice-gliclass-candle");
    assert!(registered_backend(&candle).is_none(),"fdc-lattice-gliclass-candle matches no registration");
    assert_eq!(super::super::product_backend(&candle).map(|_|()),
        Err(RuntimeFailure::UnsupportedPackage),"candle lattice: product_backend");
}
