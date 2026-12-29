use std::time::Instant;

use super::*;
use super::logging_switched_off::logging_switched_off;
#[cfg(unix)]
use super::parse_log_output::parse_log_output;

mod canary_token;
mod no_unified_log;
mod refusal_since;
