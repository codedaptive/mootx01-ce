// codechi:test zut
use super::vitisai_config;
use serde_json::json;

#[test]
fn vitisai_config_puts_the_features_in_the_vaiml_partition_pass() {
    let cases = [
        (vec![], json!({"passes": [{"name": "vaiml_partition", "vaiml_config": {"experiment_features": []}}]})),
        (vec!["PartitionBarrier".to_owned()],
         json!({"passes": [{"name": "vaiml_partition", "vaiml_config": {"experiment_features": ["PartitionBarrier"]}}]})),
        (vec!["B".to_owned(), "A".to_owned()],
         json!({"passes": [{"name": "vaiml_partition", "vaiml_config": {"experiment_features": ["B", "A"]}}]})),
    ];
    for (features, expected) in cases {
        assert_eq!(vitisai_config(&features), expected, "{features:?}");
    }
}
