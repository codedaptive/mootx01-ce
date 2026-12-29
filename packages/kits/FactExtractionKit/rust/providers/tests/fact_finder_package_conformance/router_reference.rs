use fact_extraction_kit_providers::FactFinderPackage;
use serde_json::Value;
use std::collections::BTreeMap;

/// Router parity against an export's reference, no model run
/// (`KGF_ROUTER_REFERENCE` names its `router/router_reference.json`; ignored
/// unless run with `--ignored`, and refused without the variable): the package beside the reference
/// (`candle/`) loads through the product reader, and each finder's router
/// (config, threshold mode, ceiling as loaded) routes every reference span's
/// probabilities as a one-span record; the send list, order included, must be
/// the lab's. The reference holds no bins, so the bins checked are the rule
/// for a finder with one variant: bins 1 and 3 empty. Every difference is
/// printed with the record id, the expected and the routed list, then the
/// per-finder candidate, send and bin counts. Swift:
/// `theRouterMatchesTheExportReference`.
#[test]
#[ignore = "set KGF_ROUTER_REFERENCE to a finder export's router/router_reference.json and run with --ignored"]
fn the_router_matches_the_export_reference() {
    let path = std::env::var_os("KGF_ROUTER_REFERENCE")
        .filter(|p| !p.is_empty())
        .expect("set KGF_ROUTER_REFERENCE to a finder export's router/router_reference.json");
    let path = std::path::PathBuf::from(path);
    let package = FactFinderPackage::load(&path.parent().unwrap().join("candle"), None).unwrap();
    let reference: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    let spans = reference["spans"].as_array().unwrap();
    let mut failures = Vec::new();
    for finder in &package.finders {
        let (mut candidates, mut sent, mut bins) = (0usize, 0usize, [0usize; 3]);
        for span in spans {
            let group = &span["groups"][finder.name.as_str()];
            let probabilities: BTreeMap<String, Vec<BTreeMap<String, f64>>> =
                serde_json::from_value::<BTreeMap<String, BTreeMap<String, f64>>>(group["probabilities"].clone())
                    .unwrap_or_else(|e| panic!("{}: {e}", span["row_id"]))
                    .into_iter()
                    .map(|(variant, by_template)| (variant, vec![by_template]))
                    .collect();
            let want: Vec<String> = serde_json::from_value(group["send"].clone()).unwrap();
            let record = fact_extraction_kit::record_bytes(&probabilities, &finder.router);
            let output = fact_extraction_kit::route_record(&record.bytes, &record.trusted_spans, &finder.router,
                package.router.mode, package.router.ceiling);
            let routed: Vec<String> = output.send.iter().map(|s| s.template.clone()).collect();
            if routed != want {
                failures.push(format!("{}#{} {}: expected {want:?}, got {routed:?}",
                    span["row_id"].as_str().unwrap(), span["span_index"], finder.name));
            }
            candidates += finder.router.templates.len();
            sent += routed.len();
            for item in &output.send {
                bins[usize::from(item.bin) - 1] += 1;
            }
            // Each sent template is in exactly one bin's bitmap.
            assert_eq!(output.bitmaps.iter().map(|b| b.count_ones() as usize).sum::<usize>(), output.send.len());
        }
        if finder.router.variants.len() == 1 {
            assert!(bins[0] == 0 && bins[2] == 0, "{}: one variant routes bin 2 only", finder.name);
        }
        println!("router-reference {}: spans={} candidates={candidates} sent={sent} bin1={} bin2={} bin3={} mode={} ceiling={}",
            finder.name, spans.len(), bins[0], bins[1], bins[2], package.router.mode.name(), package.router.ceiling);
    }
    for failure in &failures {
        println!("router-reference FAIL {failure}");
    }
    println!("router-reference failures={}", failures.len());
    assert!(failures.is_empty());
}
