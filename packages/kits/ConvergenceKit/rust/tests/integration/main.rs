// The integration group's one test program; run it with GROUP=integration. Each file in this
// directory is added here as `mod <file>;`: autotests is off in the manifest, so a file that is
// not listed does not run.

mod federation_append_only_insert_then_delete_tests;
mod federation_batch_delete_then_upsert_tests;
mod federation_push_hlc_refusal_tests;
mod federation_storage_layout_refusal_tests;
mod update_body_adoption_tests;
