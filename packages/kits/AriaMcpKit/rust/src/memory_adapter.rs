//! Anthropic memory_20250818 tool adapter.
//!
//! One item per file under `memory_adapter/`; this file declares them,
//! re-exports `dispatch_memory` at its `crate::memory_adapter::` path, and
//! defines the `or_reply!` macro the command files use. The macro stays here,
//! above the `mod` lines, because a `macro_rules!` macro is visible only in the
//! text that follows its definition.

/// Unwrap a storage step, or return its ready `isError` reply from the runner.
macro_rules! or_reply {
    ($step:expr) => {
        match $step {
            Ok(value) => value,
            Err(reply) => return Ok(reply),
        }
    };
}

mod adapter_paths;
mod children_of;
mod content_limits;
mod dispatch_memory;
mod file_drawer;
mod find_drawer;
mod memory_create;
mod memory_delete;
mod memory_insert;
mod memory_rename;
mod memory_str_replace;
mod memory_view;
mod new_frame;
mod path_to_room;
mod read_wing;
mod storage_failure;
mod string_argument;
mod validate_path;
mod vpath;
mod withdraw_drawer;

pub use dispatch_memory::dispatch_memory;
