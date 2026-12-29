// modules/laneErrorText.js: the text for each `error` code of a lane reply
// (MOOT_MGR SPEC §14, §17.1). gen_static_assets.sh and rust/build.rs compose it
// into the served /app.js in the order app.parts lists. lanePanel.js's replyText
// is its one caller; laneConnection.js, laneCall.js, estateSetupPanel.js,
// reviewCenterPanel.js, lanControlPanel.js, obsidianSyncPanel.js,
// transferPanel.js and serviceControlPanel.js show these texts through replyText.

// The text for a lane reply's `error` code. A code not listed in the table is
// shown inside "The daemon refused the request (<code>)."; Object.hasOwn keeps
// inherited names such as "toString" out of the table.
function laneErrorText(code) {
  const LANE_ERROR_TEXT = {
    unauthorized: "The daemon refused the password.",
    password_too_short: "The new password must be at least 12 characters.",
    password_not_set: "The daemon has no password yet. Open a setup window in the mootx01 app, then connect with its setup code and a new password.",
    setup_refused: "The daemon refused the setup: no setup window is open, or the setup code is wrong.",
    throttled: "Too many failed attempts.",
    busy: "The daemon is busy; try again.",
    unavailable: "The daemon could not check the password right now.",
    lane_not_running: "The daemon's manager lane is not running: it has published no lane port.",
    lane_unreachable: "moot-mgr could not reach the daemon's manager lane.",
    weak_verifier: "The daemon asked for a password check other than the lane's fixed one, so moot-mgr sent no proof.",
    daemon_not_verified: "moot-mgr could not verify the daemon.",
    credential_stale: "The daemon's password changed since moot-mgr connected. Enter the password again.",
    bad_response: "The daemon's manager lane sent a reply moot-mgr could not read.",
    invalid_request: "moot-mgr could not read the request: fill in every field.",
    invalid_path: "The path must be absolute and name a file or folder that exists.",
    invalid_file_name: "The file name must be 1 to 255 bytes, with no slash or backslash, and not \".\" or \"..\".",
    // The codes below come from feature routes (/api/lane/...), through laneCall.js.
    needs_password: "moot-mgr is not connected to the daemon. Connect above first.",
    not_in_scope: "The daemon's manager lane does not serve this call.",
    reply_too_large: "The daemon's reply was larger than moot-mgr accepts.",
    rpc_error: "The daemon could not answer this call.",
    // laneReplyText adds the daemon's own refusal code to this one.
    tool_refused: "The daemon refused this call.",
    // The daemon's estate and review reason codes, as moot-mgr's estate and
    // review routes pass them on (filtered: any other reason arrives as unknown).
    // estateSetupPanel.js and reviewCenterPanel.js show them through replyText.
    "action-refused": "The daemon refused this action.",
    "action-conflict": "This action conflicts with the estate's current state.",
    "authority-insufficient": "This connection does not have the authority for this action.",
    "daemon-blocked": "The daemon is blocked and cannot make this change now.",
    "review-session-stale": "The review session is out of date. Open it again.",
    "ever-accepted": "A record that was once accepted is kept.",
    "above-unlock": "The records are above this connection's level. Review them in the mootx01 app.",
    "estate-corrupt": "The estate is damaged.",
    "estate-incompatible": "The estate is not compatible with this daemon.",
    "estate-key-missing": "The estate's key is missing.",
    "estate-missing": "The estate could not be found.",
    "format-unsupported": "This daemon cannot open the estate's format: it was written by a newer mootx01, or in a format older than this daemon can upgrade.",
    "migration-interrupted": "The estate's migration was interrupted.",
    "migration-required": "The estate must be migrated before it can be opened.",
    "operation-cancelled": "The estate operation was cancelled.",
    "posture-mismatch": "The estate's encryption setting does not match its database file or key, so the daemon did not open it.",
    "unexpected-failure": "The daemon hit an unexpected failure.",
    // The LAN, Obsidian and transfer reason codes, filtered the same way.
    // lanControlPanel.js, obsidianSyncPanel.js and transferPanel.js show them
    // through replyText.
    "lan-authority-missing": "This connection does not have the authority to share on the LAN.",
    "lan-policy-forbidden": "The estate's policy does not allow LAN sharing.",
    "lan-network-unavailable": "No local network is available for LAN sharing.",
    "lan-credential-expired": "The LAN sharing credential has expired. Start LAN sharing again.",
    "vault-authorization-missing": "The daemon has no access to an Obsidian vault yet. Select the vault first.",
    "vault-access-revoked": "The daemon's access to the Obsidian vault was withdrawn. Select the vault again.",
    "sync-not-retryable": "This sync cannot be retried.",
    "plan-stale": "The transfer plan is out of date. Make a new plan.",
    "policy-refused": "The estate's policy does not allow this transfer.",
    "permission-revoked": "The permission for this file or folder was withdrawn. Choose it again.",
    "job-interrupted": "The transfer stopped when the daemon stopped. The daemon keeps it waiting and does not run it again, and cancelling it leaves it waiting. Make a new plan to start the transfer again.",
    "destination-exists": "Something already exists at the export destination, and nothing was replaced. Choose another destination.",
    unknown: "The daemon gave a reason moot-mgr does not know.",
    // moot-mgr's own codes, not the daemon's: the service routes
    // (/api/lane/service) run launchctl themselves and never reach the daemon.
    // serviceControlPanel.js shows them through replyText.
    service_busy: "moot-mgr is already starting or stopping the daemon; try again when it finishes.",
    service_not_installed: "The daemon's launch agent is not installed for this user, so it cannot be started.",
    launchctl_failed: "launchctl could not complete the request for the daemon's service.",
    launchctl_timeout: "launchctl did not answer in time.",
    launchctl_unreadable: "moot-mgr could not read launchctl's answer.",
  };
  return Object.hasOwn(LANE_ERROR_TEXT, code)
    ? LANE_ERROR_TEXT[code]
    : "The daemon refused the request (" + code + ").";
}
