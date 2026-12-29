//! Shared default output paths for the five bench binaries; the bins' shared
//! `DEFAULT_SEED`, stress-test's and topk-bench's timing windows
//! (`WARMUP_FULL`, `MEASURE_FULL`, `WARMUP_QUICK`, `MEASURE_QUICK`), ml-bench's
//! `BENCH_ESTATE` tag and the `platform_arch` string; plus fdc-bench output
//! writing (`write_output_file`, `write_report`, `WriteFailure`,
//! `cannot_write_message`) and `fdc_workloads`.

mod bench_estate;
mod cannot_write_message;
mod default_output_dir;
mod default_output_dir_in;
mod default_output_file;
mod default_seed;
mod fdc_workloads;
mod platform_arch;
mod timing_windows;
mod write_failure;
mod write_output_file;
mod write_report;

pub use bench_estate::BENCH_ESTATE;
pub use cannot_write_message::cannot_write_message;
pub use default_output_dir::default_output_dir;
pub use default_output_dir_in::default_output_dir_in;
pub use default_output_file::default_output_file;
pub use default_seed::DEFAULT_SEED;
pub use fdc_workloads::fdc_workloads;
pub use platform_arch::platform_arch;
pub use timing_windows::{MEASURE_FULL, MEASURE_QUICK, WARMUP_FULL, WARMUP_QUICK};
pub use write_failure::WriteFailure;
pub use write_output_file::write_output_file;
pub use write_report::write_report;
