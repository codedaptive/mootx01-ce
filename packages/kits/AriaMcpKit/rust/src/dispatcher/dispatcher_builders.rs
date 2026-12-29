//! `Dispatcher`'s builder-style overrides applied after `new`.

use context_distill_lib::complete_content::ReferenceExpansionLimits;
use crate::estate_posture::EstatePosture;

use super::{memory_tool_schema, Dispatcher, UpdateAdvisoryProvider};

impl Dispatcher {
    /// Builder-style override of the frozen/live posture. The serve host
    /// derives the posture through the environment in `new`; tests and
    /// hosts that resolved the flag themselves pass it here so the process
    /// environment is never consulted (std::env is process-global and the
    /// test runner is parallel).
    pub fn with_posture(mut self, posture: EstatePosture) -> Self {
        self.posture = posture;
        self
    }

    /// Builder-style override of the memory-tool gate. Updates both the
    /// intercept field and the tools/list catalog so they always agree.
    /// Tests use this so no env-var mutation is needed — `std::env::set_var`
    /// is not thread-safe under the parallel Rust test runner. Mirrors
    /// `with_posture`.
    pub fn with_memory_tool_enabled(mut self, enabled: bool) -> Self {
        self.memory_tool_enabled = enabled;
        // Keep tools/list in sync: the catalog and the intercept gate must
        // always agree. Add the schema when enabling (if absent); remove it
        // when disabling (if present).
        if let Some(arr) = self.tools.as_array_mut() {
            let present = arr.iter().any(|v| v["name"] == "memory");
            if enabled && !present {
                arr.push(memory_tool_schema());
            } else if !enabled && present {
                arr.retain(|v| v["name"] != "memory");
            }
        }
        self
    }

    /// Builder-style injection of the upstream-release advisory provider
    /// (see `UpdateAdvisoryProvider`). Called by the serve hosts after
    /// `new`; `None` (the default) leaves ping/status without an
    /// `update_available` line.
    pub fn with_update_advisory(mut self, provider: Option<UpdateAdvisoryProvider>) -> Self {
        self.update_advisory = provider;
        self
    }

    /// Builder-style injection of the plugin/binary version-skew advisory.
    /// Called by serve hosts after `new` when the plugin version and the
    /// binary version are known to differ. Empty string (the default) means
    /// no advisory; a non-empty value surfaces as `version_skew` in the
    /// structured data of `moot_estate_ping` and `moot_estate_status`.
    pub fn with_version_skew(mut self, skew: String) -> Self {
        self.version_skew = skew;
        self
    }

    /// Overrides the settings-derived expansion limits with the host's own bounds.
    pub fn with_reference_expansion_limits(mut self, limits: ReferenceExpansionLimits) -> Self {
        self.reference_expansion_limits = limits;
        self
    }

    /// Builder-style injection of the host roster: one `EstateHostStatus` per
    /// `EstateHost` the serve runs. The statuses are read live, so a duty state
    /// that changes after this call still shows in `/api/admin/estates`.
    pub fn with_estate_hosts(mut self, hosts: Vec<crate::estate_host::EstateHostStatus>) -> Self {
        self.estate_hosts = hosts;
        self
    }
}
