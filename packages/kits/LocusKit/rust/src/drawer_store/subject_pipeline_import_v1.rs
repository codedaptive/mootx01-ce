/// Pipeline-version tag for subjects provided by a batch seed file via
/// the `moot_json_import` lane (schema v1.1). Sits at the bottom of the
/// trust ladder — regenerable by every higher-tier producer. Records
/// imported without a subject carry NULL and are ordinary subject-debt
/// candidates.
pub const SUBJECT_PIPELINE_IMPORT_V1: &str = "import-v1";
