// modules/topologyDefaultView.js: the topology view the page opens on. gen_static_assets.sh
// and rust/build.rs compose it into the served /app.js in the order app.parts lists;
// topologyViewEntry.js calls it with GET /api/config's reply (an empty object when that read fails).
//
// The stored default when this page knows that view, else the first view: a
// default saved by a build with more views never leaves the page blank.
function topologyDefaultView(config, viewIds) {
  const stored = config.topologyDefaultView;
  return typeof stored === "string" && viewIds.includes(stored) ? stored : viewIds[0];
}
