import { areaChain } from "./areaChain.mjs";
import { areaStart } from "./areaStart.mjs";
import { areaTeardown } from "./areaTeardown.mjs";

// Topology view "a", the area map ("area is drawers"): each estate a disc,
// wings circle-packed in it by drawer count, rooms packed in their wing and
// floating by recency, an open room's drawers on its chest-group regions;
// drawn from GET /api/topology/estates and the v4 levels of /api/graph.
// deps = { root, fetchJSON(path, signal) → Promise, onEvent(handler) →
// unsubscribe }: root holds the area markup (index.html #areaRoot), handler
// gets each live event as an object. Nothing else on the page is read.
// mount(place) draws at place = { estates: [ids], wing: id | null, room: id |
// null } (null: the primary estate) and returns { place(), unmount() }, the
// handle topologyViewSwitcher keeps.
export function areaView(deps) {
  function mount(place) {
    const root = deps.root;
    const status = root.querySelector("#areaStatus");
    const start = place ? { estates: Array.isArray(place.estates) ? place.estates : [],
      wing: place.wing ?? null, room: place.room ?? null } : null;
    const abort = new AbortController();
    let s = null;
    const say = (text) => { status.textContent = text; status.hidden = !text; };
    root.hidden = false;
    deps.fetchJSON("/api/topology/estates", abort.signal).then((payload) => {
      if (abort.signal.aborted) return;
      const rows = payload && payload.wireShape === "topology-v4" && Array.isArray(payload.estates)
        ? payload.estates : [];
      if (rows.length) s = areaStart(deps, rows, start);
      else say("No hosted estate to draw.");
    }, (error) => {
      if (!abort.signal.aborted && error.name !== "AbortError") say("The topology estates could not be read.");
    });
    return {
      // A place still waiting for its wing or room to load reads back as given.
      place() {
        if (!s) return start;
        const c = areaChain(s.sel);
        return { estates: [...s.shown],
          wing: c.wing ? c.wing.id : s.pending ? s.pending.wing : null,
          room: c.room ? c.room.id : s.pending ? s.pending.room : null };
      },
      unmount() {
        abort.abort();
        if (s) areaTeardown(s);
        say("");
        root.hidden = true;
      },
    };
  }

  return { id: "a", label: "Area map", mount };
}
