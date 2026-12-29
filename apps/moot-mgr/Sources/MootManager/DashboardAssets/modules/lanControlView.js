// modules/lanControlView.js: what the LAN control panel shows (MOOT_MGR SPEC §17
// feature 7). gen_static_assets.sh and rust/build.rs compose it into the served
// /app.js before lanControlPanel.js, in the order app.parts lists;
// lanControlPanel.js calls it once and renders through what it returns.
//
// lanControlView(reasonText) returns { lines, statusLines, policyLines,
// outcomeText, actions }: statusLines(data) and policyLines(data) are the lines
// for GET /api/lane/lan and /api/lane/lan/policy; outcomeText(verb, data) is the
// line for a write reply; actions(act, confirming) builds the buttons, or the
// confirm step for Stop. reasonText(code) is lanePanel's text for a daemon
// reason code; the raw code is never shown. The daemon's strings reach the page
// through textContent only, never as markup.
function lanControlView(reasonText) {
  const STATE_TEXT = {
    stopped: "stopped", starting: "starting", active: "active",
    interrupted: "interrupted", blocked: "blocked", failed: "failed",
  };
  const AUTH_TEXT = { valid: "valid", expired: "expired", notObtained: "not obtained" };
  // The text for each verb moot-mgr posted; the reply's action is that verb.
  const ACTION_TEXT = { start: "Start sent", stop: "Stop sent", "refresh-eligibility": "Eligibility check sent" };

  function label(table, value) {
    return Object.hasOwn(table, value) ? table[value] : String(value);
  }

  function node(tag, text) {
    const element = document.createElement(tag);
    element.textContent = text;
    return element;
  }

  function button(text, onClick) {
    const element = node("button", text);
    element.className = "btn";
    element.type = "button";
    element.addEventListener("click", onClick);
    return element;
  }

  function lines(texts) {
    return texts.map(text => node("p", text));
  }

  function endpointLines(data) {
    const out = [];
    if (typeof data.endpoint === "string") out.push("Endpoint: " + data.endpoint);
    if (typeof data.authentication === "string") out.push("Authentication: " + label(AUTH_TEXT, data.authentication) + ".");
    return out;
  }

  function reasonLines(data) {
    return typeof data.reason === "string" ? [reasonText(data.reason)] : [];
  }

  function statusLines(data) {
    return ["LAN sharing: " + label(STATE_TEXT, data.state) + ".", ...endpointLines(data), ...reasonLines(data)];
  }

  function policyLines(data) {
    return [
      data.eligibleCount + " records may be shared on the LAN; " + data.ineligibleCount + " may not.",
      "Policy: " + data.policyDescription,
    ];
  }

  // A reply with no outcome is the envelope only: the action was still sent.
  function outcomeText(verb, data) {
    const parts = [label(ACTION_TEXT, verb) + (typeof data.outcome === "string" ? ": " + data.outcome : "") + "."];
    if (typeof data.eligibleCount === "number") {
      parts.push(data.eligibleCount + " eligible, " + data.ineligibleCount + " not eligible.");
    }
    return [...parts, ...endpointLines(data), ...reasonLines(data)].join(" ");
  }

  // Stop sends nothing until Confirm: this names what it does.
  function actions(act, confirming) {
    if (confirming) {
      return [
        node("p", "Stop LAN sharing? Devices on the network lose access until it is started again."),
        button("Confirm", act.confirm),
        button("Cancel", act.cancel),
      ];
    }
    return [button("Start", act.start), button("Stop", act.stop), button("Refresh eligibility", act.refreshEligibility)];
  }

  return { lines, statusLines, policyLines, outcomeText, actions };
}
