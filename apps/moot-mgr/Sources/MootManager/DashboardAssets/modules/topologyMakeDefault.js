// modules/topologyMakeDefault.js: the Topology bar's Make-default button, which
// stores the shown view as the one the page opens on (MOOT_MGR SPEC §17.1).
// gen_static_assets.sh and rust/build.rs compose it into the served /app.js in the
// order app.parts lists; app.js calls it once after the view picker is filled.
//
// views is the list the switcher was built from (for the shown view's label);
// switcher.current() is the shown view's id, or null; call is
// laneCall(lane.token, lane.replyText), so the write carries the typed control
// token. The button stays hidden while there is one view: with nothing to
// choose between there is no default to make. One POST per click.
function topologyMakeDefault($, views, switcher, call) {
  const button = $("#topoMakeDefault");
  const status = $("#topoDefaultStatus");
  button.hidden = views.length < 2;
  button.addEventListener("click", async () => {
    const id = switcher.current();
    if (!id) return;
    const result = await call.post("/api/control/topology/default-view", { view: id });
    const view = views.find(entry => entry.id === id);
    status.textContent = result.ok ? view.label + " opens by default." : result.text;
    status.hidden = false;
  });
}
