// modules/topologyViewSwitcher.js: which topology view is mounted. gen_static_assets.sh
// and rust/build.rs compose it into the served /app.js in the order app.parts lists;
// app.js's RENDER.topology, show() and the view picker drive it.
//
// views: [{ id, label, mount(place) }], where mount draws the view at place (null
// for the view's own start) and returns a handle { place(), unmount() }. A switch
// carries the outgoing view's place to the incoming one, so the page keeps its
// estate and focus without a reload.
function topologyViewSwitcher(views) {
  let current = null;

  // An unknown id shows the first view; if that view is already shown, nothing changes.
  function show(id) {
    const view = views.find(entry => entry.id === id) || views[0];
    if (current && current.id === view.id) return;
    const place = current ? current.handle.place() : null;
    if (current) current.handle.unmount();
    current = { id: view.id, handle: view.mount(place) };
  }

  function teardown() {
    if (current) current.handle.unmount();
    current = null;
  }

  return {
    ids: () => views.map(view => view.id),
    current: () => (current ? current.id : null),
    show,
    teardown,
  };
}
