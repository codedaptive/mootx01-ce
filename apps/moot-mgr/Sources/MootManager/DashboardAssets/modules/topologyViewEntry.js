// modules/topologyViewEntry.js: entering the Topology view and its view picker.
// gen_static_assets.sh and rust/build.rs compose it into the served /app.js in the
// order app.parts lists; app.js's RENDER.topology calls enter() and its wiring
// calls fillPicker() once.
//
// deps: { $, views, switcher, fetchConfig, defaultView }. views is the list the
// switcher was built from (for the picker's labels); fetchConfig() reads
// GET /api/config and returns a promise; defaultView is topologyDefaultView.
function topologyViewEntry(deps) {
  // The view to show on entering Topology: the configured default, read once per
  // page load (a failed read leaves the first view), then the picker's last choice.
  let choice = null;

  // A user who has left Topology before the config answers gets nothing mounted.
  async function enter() {
    choice = choice || deps.fetchConfig().catch(() => ({}))
      .then(config => deps.defaultView(config, deps.switcher.ids()));
    const id = await choice;
    const active = deps.$(".view.on");
    if (!active || active.dataset.view !== "topology") return;
    deps.$("#topoViewPicker").value = id;
    deps.switcher.show(id);
  }

  // One option per view; the picker stays hidden while there is one view.
  function fillPicker() {
    const picker = deps.$("#topoViewPicker");
    deps.views.forEach(view => {
      const option = document.createElement("option");
      option.value = view.id;
      option.textContent = view.label;
      picker.appendChild(option);
    });
    picker.hidden = deps.views.length < 2;
    picker.addEventListener("change", () => {
      choice = Promise.resolve(picker.value);
      deps.switcher.show(picker.value);
    });
  }

  return { enter, fillPicker };
}
