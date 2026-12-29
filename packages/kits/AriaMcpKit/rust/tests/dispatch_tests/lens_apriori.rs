// codechi:test zit
//! moot_lens_apriori tool description.

use aria_mcp::tool_list::build_tool_list;

// apriori mines the estate AUDIT LOG (not drawer bitmaps) and renders items in
// the verbose format "Item(field: F, value: V)".
//
// The format is a shared wire contract: rules render `AprioriRule.antecedent[n]`
// through Swift's default struct interpolation, and the compact form "F:V" must
// never appear in rules output.

#[test]
fn lens_apriori_description_matches_swift_spec() {
    // The tool_list description for moot_lens_apriori must state audit log,
    // not bitmap fingerprints.
    let tools = build_tool_list();
    let arr = tools.as_array().expect("build_tool_list must return an array");
    let apriori_desc = arr
        .iter()
        .find(|t| t["name"].as_str() == Some("moot_lens_apriori"))
        .and_then(|t| t["description"].as_str())
        .unwrap_or("");
    assert!(
        apriori_desc.contains("audit log"),
        "moot_lens_apriori description must mention 'audit log' (matching Swift spec); got: {apriori_desc}"
    );
    assert!(
        !apriori_desc.contains("bitmap fingerprints"),
        "moot_lens_apriori description must not mention 'bitmap fingerprints' (old wrong source); got: {apriori_desc}"
    );
}
