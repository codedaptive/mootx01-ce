//! R-140 G-1 (a), mootx01 leg (R-140): `commands::dispatch` records
//! `recall_compression.ort_library` from the configuration directory as the process ONNX Runtime
//! path before it runs any dispatched command.
//!
//! The span-encode step of `mootx01 upgrade --backfill-only` builds its encoder without the serve
//! host. The encoder's ONNX graph set calls `onnx_runtime_lib::initialize(None)`, which takes the
//! path `configure_library_path` recorded, else `ORT_DYLIB_PATH`. With `ORT_DYLIB_PATH` unset, the
//! recorded path comes only from the `configure_onnx_runtime_from_settings` call at the top of
//! `commands::dispatch`. Without that call the span-encode line reports
//! `no ONNX Runtime library: set ort_library or ORT_DYLIB_PATH`.
//!
//! The behaviour test runs the binary with `ORT_DYLIB_PATH` unset and only `ort_library` set, to a
//! path that does not exist and is never created. The span-encode line must carry the owner's
//! `LibraryNotFound` refusal that names it, `ONNX Runtime library not found at <path>`. That shows
//! the configured path reached the ONNX Runtime owner. It does not show a live load: nothing is
//! loaded, and `make test-onnx-live` covers loading a real library. The exit code is not
//! asserted, because the model-package install step in the same sequence feeds it.
//!
//! The behaviour test drives one command. The source scan holds the call ahead of the command
//! match in `dispatch`, so the path is recorded for every dispatched command, not for `upgrade`
//! alone.

//!
//! The tests live in `onnx_runtime_load_dispatch/`: the behaviour test in `configured_ort_library`,
//! the source scan in `dispatch_order`, shared setup in `staging` and `backfill_run`.

#![cfg(unix)]

mod backfill_run;
mod configured_ort_library;
mod dispatch_order;
mod staging;
