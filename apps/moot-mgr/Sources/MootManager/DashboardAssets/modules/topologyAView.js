// modules/topologyAView.js: topology view "a", the entry topologyViewSwitcher
// mounts. gen_static_assets.sh and rust/build.rs compose it into the served /app.js
// in the order app.parts lists.
//
// deps: { areaView, root, fetchJSON, onEvent }. areaView is the area map's
// entry (/area/areaView.mjs); it gets the page's area markup and helpers and
// nothing else, so the area map reads no dashboard global. The view is the area
// view's own { id, label, mount }.
function topologyAView(deps) {
  const view = deps.areaView({ root: deps.root, fetchJSON: deps.fetchJSON, onEvent: deps.onEvent });
  return { id: view.id, label: view.label, mount: view.mount };
}
