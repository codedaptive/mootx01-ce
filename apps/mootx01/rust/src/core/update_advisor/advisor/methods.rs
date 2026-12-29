//! The inherent impl of `UpdateAdvisor`: its constructors and the advisory line.

use super::UpdateAdvisor;
use crate::core::update_advisor::DEFAULT_TTL;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Maximum UTF-8 length of a release tag admitted to model-visible text.
const MAXIMUM_RELEASE_TAG_LENGTH: usize = 32;

impl UpdateAdvisor {
    /// Production constructor: reads MOOTX01_NO_UPDATE_CHECK from the
    /// process environment, real clock, default TTL.
    pub fn new(installed: &str, check: Box<dyn Fn() -> Option<String> + Send + Sync>) -> Self {
        let disabled = !std::env::var("MOOTX01_NO_UPDATE_CHECK")
            .unwrap_or_default()
            .is_empty();
        Self::with_parts(
            installed,
            DEFAULT_TTL,
            disabled,
            Box::new(Instant::now),
            check,
        )
    }

    /// Fully-injected constructor for tests (fake clock, custom TTL,
    /// explicit kill-switch state — no process-global env mutation,
    /// which races the parallel test runner).
    pub fn with_parts(
        installed: &str,
        ttl: Duration,
        disabled: bool,
        clock: Box<dyn Fn() -> Instant + Send + Sync>,
        check: Box<dyn Fn() -> Option<String> + Send + Sync>,
    ) -> Self {
        UpdateAdvisor {
            check,
            installed: installed.to_owned(),
            ttl,
            disabled,
            clock,
            state: Mutex::new(None),
        }
    }

    /// The advisory line for ping/status, or None when there is nothing
    /// to say. Bounded by the check closure's own deadline (curl
    /// --max-time in production); never panics a ping — a poisoned
    /// mutex (a prior probe panicked) degrades to silence.
    pub fn advisory(&self) -> Option<String> {
        if self.disabled {
            return None;
        }
        let now = (self.clock)();
        let mut state = match self.state.lock() {
            Ok(guard) => guard,
            Err(_) => return None,
        };
        if let Some((checked_at, ref cached)) = *state {
            if now.duration_since(checked_at) < self.ttl {
                return cached.clone();
            }
        }
        let line = (self.check)().map(|tag| {
            let release = if is_display_safe_release_tag(&tag) {
                tag.as_str()
            } else {
                "a newer release"
            };
            format!(
                "{release} is available (installed {}) — upgrade with `mootx01 upgrade`",
                self.installed
            )
        });
        *state = Some((now, line.clone()));
        line
    }
}

/// Accept only the product's stable and numbered-beta release tag grammar.
fn is_display_safe_release_tag(tag: &str) -> bool {
    if tag.is_empty() || tag.len() > MAXIMUM_RELEASE_TAG_LENGTH {
        return false;
    }
    let Some(version) = tag.strip_prefix('v') else {
        return false;
    };
    let mut dash_parts = version.split('-');
    let Some(core) = dash_parts.next() else {
        return false;
    };
    let mut core_parts = core.split('.');
    let numeric_core = (0..3).all(|_| {
        core_parts
            .next()
            .is_some_and(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()))
    }) && core_parts.next().is_none();
    if !numeric_core {
        return false;
    }
    match (dash_parts.next(), dash_parts.next(), dash_parts.next()) {
        (None, None, None) => true,
        (Some("beta"), Some(counter), None) => {
            !counter.is_empty() && counter.bytes().all(|byte| byte.is_ascii_digit())
        }
        _ => false,
    }
}

#[cfg(test)]
#[path = "methods_tests.rs"]
mod tests;
