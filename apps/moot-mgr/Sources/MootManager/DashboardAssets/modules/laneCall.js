// modules/laneCall.js: one request to a gated feature route under /api/lane/
// (MOOT_MGR SPEC §17), or to the gated topology default-view control
// (/api/control/topology/default-view, SPEC §17.1) that topologyMakeDefault.js
// posts. gen_static_assets.sh and rust/build.rs compose it into the served /app.js
// after lanePanel.js, in the order app.parts lists; app.js calls
// laneCall(lane.token, lane.replyText) and hands the result to a feature panel
// or to topologyMakeDefault.
//
// tokenOf reads the typed control token at the moment of the request; nothing
// here stores it. One fetch per call: no timer and no retry. get reads a route;
// post sends one JSON body to a route.
function laneCall(tokenOf, replyText) {
  async function send(path, body) {
    const token = tokenOf();
    if (!token) return { ok: false, text: "Enter moot-mgr's control token first." };
    const init = {
      method: body === null ? "GET" : "POST",
      cache: "no-store",
      headers: { "Accept": "application/json", "Authorization": "Bearer " + token },
    };
    if (body !== null) {
      init.headers["Content-Type"] = "application/json";
      init.body = JSON.stringify(body);
    }
    let res;
    try {
      res = await fetch(path, init);
    } catch (_) {
      return { ok: false, text: "moot-mgr did not answer. Check that it is still running." };
    }
    let reply = null;
    try { reply = JSON.parse(await res.text()); } catch (_) { reply = null; }
    if (res.status === 200 && reply) return { ok: true, data: reply };
    // The Rust server has no feature routes, so it answers 404.
    if (res.status === 404) return { ok: false, text: "Not available on this port." };
    // replyText with no reply gives lanePanel's own text for a 401 token refusal.
    if (res.status === 401 || !reply || typeof reply.error !== "string") {
      return { ok: false, text: replyText(res.status, null) };
    }
    const refused = { state: "refused", error: reply.error, retryAfterSeconds: reply.retryAfterSeconds };
    // A tool refusal (tool_refused) also names the daemon's refusal code.
    if (typeof reply.refusal === "string") refused.refusal = reply.refusal;
    return { ok: false, text: replyText(res.status, refused) };
  }

  return { get: path => send(path, null), post: send };
}
