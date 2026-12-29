import { atlasGraphPath } from "../atlas/atlasGraphPath.mjs";
import { areaOpenRoom } from "./areaOpenRoom.mjs";
import { areaStatus } from "./areaStatus.mjs";

// Fetches one room's level=room payload under its own abort controller (the
// room plan aborts it when the room is no longer wanted; a new generation or
// teardown aborts them all) and opens the room when it answers. A failure
// marks the room failed, so the plan stops asking for it, and shows one line.
export function areaLoadRoom(s, room) {
  const ctl = new AbortController();
  const gen = s.gen;
  s.roomInflight.set(room.key, ctl);
  room.loading = true;
  s.labelsDirty = true;
  // Settles this fetch; a later fetch of the same room may still be in flight.
  const settle = () => {
    const mine = s.roomInflight.get(room.key) === ctl;
    if (mine) s.roomInflight.delete(room.key);
    room.loading = s.roomInflight.has(room.key);
    s.lodDirty = s.labelsDirty = true;
    return mine;
  };
  s.deps.fetchJSON(atlasGraphPath(room.estate.id, "room", room.id), ctl.signal).then((p) => {
    if (!s.alive || gen !== s.gen) return;
    if (settle()) areaOpenRoom(s, room, p);
  }, (e) => {
    if (!s.alive || gen !== s.gen) return;
    settle();
    if (e.name === "AbortError") return;
    room.failed = true;
    s.message = "A room could not be opened; the map shows what loaded.";
    areaStatus(s);
  });
}
