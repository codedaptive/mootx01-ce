// Sets a room orb's opacity: a faint shell (0.10) while the room is open and
// its drawers are drawn, else its resting opacity (brighter when recent).
export function areaRoomOrb(s, room, open) {
  const st = s.roomPoints.geometry.getAttribute("aStyle");
  st.setY(room.slot, open ? 0.10 : room.rest);
  st.addUpdateRange(room.slot * 2, 2);
  st.needsUpdate = true;
}
