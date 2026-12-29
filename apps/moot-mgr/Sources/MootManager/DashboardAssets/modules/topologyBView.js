// modules/topologyBView.js: topology view "b", the entry topologyViewSwitcher
// mounts. gen_static_assets.sh and rust/build.rs compose it into the served /app.js
// in the order app.parts lists.
//
// deps: { atlasView, root, fetchJSON, onEvent }. atlasView is the estate atlas's
// entry (/atlas/atlasView.mjs); it gets the page's atlas markup and helpers and
// nothing else, so the atlas reads no dashboard global. The view is the atlas
// view's own { id, label, mount }.
function topologyBView(deps) {
  const view = deps.atlasView({ root: deps.root, fetchJSON: deps.fetchJSON, onEvent: deps.onEvent });
  return { id: view.id, label: view.label, mount: view.mount };
}
