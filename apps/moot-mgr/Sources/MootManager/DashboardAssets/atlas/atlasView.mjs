import { atlasStart } from "./atlasStart.mjs";
import { atlasTeardown } from "./atlasTeardown.mjs";

// Topology view "b", the estate atlas ("City at night"): estates as islands,
// wings as districts, rooms as blocks, drawers as lights on a block's shelves,
// drawn from GET /api/topology/estates and the v4 levels of /api/graph.
// deps = { root, fetchJSON(path, signal) → Promise, onEvent(handler) →
// unsubscribe }: root holds the atlas markup (index.html #atlasRoot), handler
// gets each live event as an object. Nothing else on the page is read, so the
// atlas needs no moot-mgr global. mount(place) draws at place = { estates:
// [ids], wing: id | null, room: id | null } (null: the primary estate) and
// returns { place(), unmount() }, the handle topologyViewSwitcher keeps.
export function atlasView(deps) {
  function mount(place) {
    const root = deps.root;
    const status = root.querySelector("#atlasStatus");
    const start = place ? { estates: Array.isArray(place.estates) ? place.estates : [],
      wing: place.wing ?? null, room: place.room ?? null } : null;
    const abort = new AbortController();
    let a = null;
    const say = (text) => { status.textContent = text; status.hidden = !text; };
    root.hidden = false;
    deps.fetchJSON("/api/topology/estates", abort.signal).then((payload) => {
      if (abort.signal.aborted) return;
      const estates = payload && payload.wireShape === "topology-v4" && Array.isArray(payload.estates)
        ? payload.estates : [];
      if (estates.length) a = atlasStart(deps, estates, start);
      else say("No hosted estate to draw.");
    }, (error) => {
      if (!abort.signal.aborted && error.name !== "AbortError") say("The topology estates could not be read.");
    });
    return {
      // A place still waiting for its wing to load reads back as given.
      place: () => (a ? { estates: [...a.selected],
        wing: a.focused ? a.focused.id : a.pending ? a.pending.wing : null,
        room: a.sel && a.sel.R ? a.sel.R.id : a.pending ? a.pending.room : null } : start),
      unmount() {
        abort.abort();
        if (a) atlasTeardown(a);
        say("");
        root.hidden = true;
      },
    };
  }

  return { id: "b", label: "City at night", mount };
}
