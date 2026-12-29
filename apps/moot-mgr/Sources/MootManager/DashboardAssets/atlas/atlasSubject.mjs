import { atlasDrawerEdgeLines } from "./atlasDrawerEdgeLines.mjs";

// The atlasDescribe subject of a pick { kind, I, W?, R?, i? }: the estate row
// and the wire rows it lies in, whether a wing waits for focus (the room cap),
// an open room's loaded drawers and edges, and a drawer's row and edge lines.
export function atlasSubject(hit) {
  const { I, W, R } = hit;
  const subject = { kind: hit.kind, estate: I.info, wing: W ? W.data : null, room: R ? R.data : null };
  if (hit.kind === "wing") subject.deferred = W.state === "deferred";
  if (hit.kind === "room" && R.open) subject.open = { loaded: R.open.n, edges: R.open.edges.count };
  if (hit.kind === "drawer") {
    subject.drawer = R.open.drawers[hit.i];
    subject.edgeLines = atlasDrawerEdgeLines(R.open.edges, hit.i);
  }
  return subject;
}
