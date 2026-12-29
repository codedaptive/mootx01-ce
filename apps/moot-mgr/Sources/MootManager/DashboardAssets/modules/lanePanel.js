// modules/lanePanel.js: the Daemon lane view's connect panel (MOOT_MGR SPEC
// §14, §17.1). gen_static_assets.sh and rust/build.rs compose it into the served /app.js
// after app.js, in the order app.parts lists; app.js calls lanePanel($), wires the
// three handlers it returns, and passes replyText (the text for a lane reply) to
// laneConnection.js and, with token (a function returning the typed control
// token), to laneCall.js.
//
// The page's only control calls. Each runs once per button press: no timer,
// no retry, and no call when the view opens. The 5-second connection check is
// moot-mgr's server's, shown by laneConnection.js. The control token and the
// password are read from their inputs for one request and never stored (no
// localStorage, sessionStorage, cookie or URL); token reads the input the same
// way. The setup code and password inputs are cleared as soon as they are read.
function lanePanel($) {
  const LANE_VERB_PATH = "/api/control/lane/";

  // One POST to a lane verb. The body is read as text whatever the status:
  // a lane refusal arrives as 400 and moot-mgr's own token refusal as 401.
  async function postLane(verb, token, body) {
    const init = {
      method: "POST",
      cache: "no-store",
      headers: { "Accept": "application/json", "Authorization": "Bearer " + token },
    };
    if (body) {
      init.headers["Content-Type"] = "application/json";
      init.body = JSON.stringify(body);
    }
    const res = await fetch(LANE_VERB_PATH + verb, init);
    const raw = await res.text();
    let reply = null;
    try { reply = JSON.parse(raw); } catch (_) { reply = null; }
    return { status: res.status, reply: reply };
  }

  // A reply with no `state` came from moot-mgr's own gate, or from a server
  // with no lane verbs, which answers them as unknown control verbs.
  function laneGateText(status, reply) {
    if (status === 401) {
      return "moot-mgr refused the control token. Check MOOT_MGR_CONTROL_TOKEN; with no token configured, moot-mgr's control plane stays closed.";
    }
    if (reply && typeof reply.error === "string") return "moot-mgr refused the request (" + reply.error + ").";
    return "The manager lane is not available on this server.";
  }

  function laneReplyText(status, reply) {
    if (!reply || typeof reply.state !== "string") return laneGateText(status, reply);
    if (reply.state === "connected") return "Connected to the daemon's manager lane.";
    if (reply.state === "needs_password") return "Not connected: moot-mgr holds no credential for this run. Enter the password and press Connect.";
    const code = typeof reply.error === "string" ? reply.error : "refused";
    let text = laneErrorText(code);
    if (typeof reply.refusal === "string") text += " Refusal code: " + reply.refusal + ".";
    // throttled and busy carry the daemon's Retry-After. The page only shows
    // it: nothing retries on its own.
    if (typeof reply.retryAfterSeconds === "number") {
      const secs = reply.retryAfterSeconds;
      text += " Wait " + secs + (secs === 1 ? " second" : " seconds") + " first.";
    }
    return text;
  }

  let laneBusy = false;

  function setLaneBusy(busy) {
    laneBusy = busy;
    $("#laneSubmit").disabled = busy;
    $("#laneCheck").disabled = busy;
  }

  async function laneRun(verb, token, body) {
    const out = $("#laneResult");
    setLaneBusy(true);
    out.textContent = "Contacting moot-mgr…";
    try {
      const r = await postLane(verb, token, body);
      out.textContent = laneReplyText(r.status, r.reply);
    } catch (_) {
      out.textContent = "moot-mgr did not answer. Check that it is still running.";
    } finally {
      setLaneBusy(false);
    }
  }

  function laneSetupMode() {
    return $("input[name='laneMode']:checked").value === "setup";
  }

  function laneShowMode() {
    const setup = laneSetupMode();
    $("#laneSetupFields").hidden = !setup;
    $("#laneConnectFields").hidden = setup;
    $("#laneSubmit").textContent = setup ? "Set password and connect" : "Connect";
  }

  // Returns the typed control token, or null (busy, or none typed: the user is told).
  function laneTokenOrPrompt() {
    if (laneBusy) return null;
    const token = $("#laneToken").value;
    if (token) return token;
    $("#laneResult").textContent = "Enter moot-mgr's control token first.";
    return null;
  }

  function laneSubmit() {
    const token = laneTokenOrPrompt();
    if (token === null) return;
    const setup = laneSetupMode();
    const body = setup
      ? { code: $("#laneSetupCode").value, password: $("#laneNewPassword").value }
      : { password: $("#lanePassword").value };
    $("#laneSetupCode").value = "";
    $("#laneNewPassword").value = "";
    $("#lanePassword").value = "";
    laneRun(setup ? "setup" : "connect", token, body);
  }

  function laneCheck() {
    const token = laneTokenOrPrompt();
    if (token !== null) laneRun("status", token, null);
  }

  // The typed control token, read at each call; nothing keeps it.
  function laneToken() {
    return $("#laneToken").value;
  }

  return { showMode: laneShowMode, submit: laneSubmit, check: laneCheck, replyText: laneReplyText, token: laneToken };
}
