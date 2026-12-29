use super::fact_extraction_off_support::estate;

macro_rules! absent_defaults {
    ($feature_case:ident, $worker_case:ident, $task:literal, $expected:literal) => {
        #[test]
        fn $feature_case() {
            let (kit, handle, _) = estate();
            assert_eq!(kit.feature_preference(&handle, $task).unwrap().enabled, $expected);
        }

        #[test]
        fn $worker_case() {
            let (kit, handle, _) = estate();
            let preferences = kit.worker_preferences(&handle).unwrap();
            let json: serde_json::Value = serde_json::from_str(&preferences[&format!("feature_preference.{}", $task)]).unwrap();
            assert_eq!(json["enabled"].as_bool(), Some($expected));
        }
    };
}
absent_defaults!(feature_fact_extraction_absent, workers_fact_extraction_absent, "fact-extraction", false);
absent_defaults!(feature_lattice_score_absent, workers_lattice_score_absent, "lattice-score", true);
