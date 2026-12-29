//! Setup shared by the `control_channel` tests: the accept-thread channel builder, request
//! thread and wait bounds (support/accept_thread.rs, Unix only, like the tests that use it),
//! and the reader fakes of the `read_line_with_deadline` tests (support/reader_fakes.rs).
//! The setup is one module split across support/ because in one file it would pass the
//! 150-line limit (small-files rule 3); the tests import it only through this file.

#[cfg(unix)]
mod accept_thread;
mod reader_fakes;

#[cfg(unix)]
pub(crate) use accept_thread::{
    lifecycle_channel_with, request_on_thread, EVENT_WAIT, HOLD_SAFETY_BOUND,
};
pub(crate) use reader_fakes::{
    assert_stalled_read_times_out, DelayedReader, InterruptedReader, TripwireReader,
};
