//! The manager's systemd unit text.

/// The mgr unit: runs `moot-mgr serve`. The control channel requires a
/// bearer token (>=16 chars); registration generates one and bakes it into
/// the unit, which is written 0600.
pub fn mgr_unit(mgr_binary_path: &str, control_token: &str) -> String {
    format!(
        "[Unit]\n\
         Description=moot-mgr resident host (dashboard + control channel)\n\
         After=mootx01.service\n\
         \n\
         [Service]\n\
         ExecStart={mgr_binary_path} serve\n\
         Restart=on-failure\n\
         RestartSec=2\n\
         Environment=MOOT_MGR_CONTROL_TOKEN={control_token}\n\
         \n\
         [Install]\n\
         WantedBy=default.target\n"
    )
}

#[cfg(test)]
#[path = "mgr_unit_tests.rs"]
mod tests;
