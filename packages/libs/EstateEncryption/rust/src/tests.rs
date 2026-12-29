//! The crate's core unit tests: estate classification, export, verification, the swap,
//! `migrate`, table-name quoting and the display escape. Each behaviour is one module
//! below; the helpers more than one of them uses are in `support`.

mod support;

mod classification;
mod destination_quoting;
mod detection;
mod display_escape;
mod exec_error_text;
mod export_verify_swap;
mod migrate;
mod migrate_outcomes;
mod quoted_list_entries;
mod swap_outcomes;
mod swap_seam_answers;
mod table_name_quoting;
