use super::*;

pub fn disable(
    home: &Path,
    yes: bool,
    restore_all: bool,
    no_restore: bool,
    daemon: &dyn DaemonHttp,
) -> Result<(), String> {
    let claude_dir = home.join(".claude");
    let settings_path = claude_dir.join("settings.json");
    let hook_path = hook_script_path_for_home(home);
    let hook_path_str = hook_path.to_string_lossy().into_owned();

    let current_settings = match decide_disable(
        || read_settings(&settings_path),
        &hook_path_str,
        yes,
        &mut io::stdin().lock(),
        &mut io::stdout(),
    )? {
        DisableDecision::Proceed(settings) => settings,
        DisableDecision::NotEnabled | DisableDecision::Cancelled => return Ok(()),
    };

    disable_steps(&settings_path, &claude_dir, &hook_path, current_settings, &mut |step| {
        println!("{}", disable_step_line(step, &hook_path))
    })
    .map_err(|f| f.to_string())?;
    println!("  ✓ Harness Memory Mode disabled");

    let port = crate::core::daemon_client::resolved_port();
    offer_restore(
        daemon,
        port,
        &mut io::stdin().lock(),
        &mut io::stdout(),
        restore_all,
        yes,
        no_restore,
        &claude_dir,
    )
    .map_err(|e| format!("write restore offer: {e}"))?;

    Ok(())
}
