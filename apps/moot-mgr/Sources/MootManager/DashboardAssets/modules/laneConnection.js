// modules/laneConnection.js: the Daemon lane view's connection status line
// (MOOT_MGR SPEC §14, §17 feature 1). gen_static_assets.sh and rust/build.rs
// compose it into the served /app.js last, after serviceControlPanel.js, in the
// order app.parts lists. app.js calls laneConnection($, lane.replyText), then
// start() on what it returns, and hands that to serviceControlPanel.js, which
// calls refresh() when a service read says the daemon is running.
//
// moot-mgr's server runs the 5-second connection check on its own timer and
// serves the last result at the ungated GET /api/lane (S-555 item 6). The page
// only reads that result, so it holds no control token for it: it sends no
// token header and never reads the token input. It reads once when the lane
// view is opened and every 5 s while that view is shown.
function laneConnection($, replyText) {
  const PAUSED = " Automatic checks are paused until you press Connect or Check connection.";

  // replyText is lanePanel's text for a lane reply; a 404 (a server without
  // GET /api/lane) and a reply that is not JSON both reach it as no reply.
  function statusText(status, reply) {
    if (status === 404 || !reply) return replyText(status, null);
    let text = reply.state === "not_checked" ? "Not checked yet." : replyText(status, reply);
    if (reply.automatic === false) text += PAUSED;
    if (typeof reply.checkedAt === "string") {
      text += " Checked at " + new Date(reply.checkedAt).toLocaleTimeString() + ".";
    }
    return text;
  }

  async function refresh() {
    const out = $("#laneConnection");
    try {
      const res = await fetch("/api/lane", { cache: "no-store", headers: { "Accept": "application/json" } });
      const raw = await res.text();
      let reply = null;
      try { reply = JSON.parse(raw); } catch (_) { reply = null; }
      out.textContent = statusText(res.status, reply);
    } catch (_) {
      out.textContent = "moot-mgr did not answer. Check that it is still running.";
    }
  }

  function laneShown() {
    const active = $(".view.on");
    return active !== null && active.dataset.view === "lane";
  }

  function start() {
    $('.navitem[data-view="lane"]').addEventListener("click", refresh);
    setInterval(function () {
      if (laneShown()) refresh();
    }, 5000);
  }

  return { start, refresh };
}
