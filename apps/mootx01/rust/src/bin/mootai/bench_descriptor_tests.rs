// codechi:test zut
use model_runtime_kit::{model_bench, ModelPackageDescriptor};

use crate::bench_options::BenchOptions;
use crate::workload::Workload;

#[test]
fn classifier_descriptor_refusal() {
    for (input_limit, package_id) in [
        (0, "324d3cbb7cf9ea90a09955d69ad213258a7688a65d195f36174ca51604dfd5d5"),
        (-1, "178d02534231fe22a1aa390059d6433d8ba996fcc30b3d05b5e5d8f08d4985da"),
    ] {
        let label = format!("inputLimit {input_limit}");
        let json = format!(
            r#"{{"packageID":"{package_id}","checkpointRevision":"r","assets":[],"tokenizerHash":"","architecture":"arch","precision":"fp16","backendABI":"abi","adapterVersion":"a","supportedTaskKinds":["classify"],"languages":["en"],"inputLimit":{input_limit},"outputLimit":0,"installedBytes":0,"estimatedPeakBytes":1}}"#
        );
        let decoded = ModelPackageDescriptor::decode_json(json.as_bytes());
        assert_eq!(decoded.is_ok(), input_limit == 0, "{label}");
        if let Ok(descriptor) = decoded {
            assert_eq!(descriptor.derived_package_id(), Ok(package_id.to_string()), "{label}");
        }
        let workload = Workload::classifier(json.as_bytes(), &[r#"{"text":"Ada wrote","labels":[{"id":"born","text":"born in"}],"multiLabel":true,"taskRecipe":"r","limit":2}"#.to_string()]);
        assert!(workload.is_ok(), "{label}: classifier returned an error");
        let workload = workload.unwrap();
        let options = BenchOptions { kind: "classifier".into(), repeats: 1, ..Default::default() };
        let host = workload.host(&options);
        let report = workload.run(&host, &options, model_bench::BenchPlan::repeats(1), &mut || {});
        assert_eq!(report.kind, "classifier", "{label}");
        assert_eq!(report.inputs, 1, "{label}");
        assert_eq!(report.first_failure, Some("unsupportedPackage".to_string()), "{label}");
        assert_eq!(report.load_seconds, None, "{label}");
        assert_eq!(report.items, 0, "{label}");
    }
}
