import * as THREE from "three";
import { OrbitControls } from "/OrbitControls.js";
import { areaControls } from "./areaControls.mjs";
import { areaFrame } from "./areaFrame.mjs";
import { areaLegend } from "./areaLegend.mjs";
import { areaLive } from "./areaLive.mjs";
import { areaLoadEstates } from "./areaLoadEstates.mjs";
import { areaPick } from "./areaPick.mjs";
import { areaPlace } from "./areaPlace.mjs";
import { areaPointer } from "./areaPointer.mjs";
import { areaProject } from "./areaProject.mjs";
import { areaResize } from "./areaResize.mjs";

const IDS = ["estates", "kg", "lattice", "communities", "labelsToggle", "home", "stage", "canvas", "labels", "crumbs",
  "inspector", "legend", "feed", "status", "tip", "progress"];
const pressed = (button) => button.getAttribute("aria-pressed") === "true";

// Starts one area-map run in deps.root over the estate rows of GET
// /api/topology/estates, at place (areaPlace: the place's hosted estates,
// else the primary row). The toggles start as their buttons' aria-pressed
// says, so a remount keeps the user's choice. Returns the run state; every
// listener, fetch and GPU resource it makes is ended by areaTeardown.
export function areaStart(deps, rows, place) {
  const el = Object.fromEntries(IDS.map((id) => [id, deps.root.querySelector("#area" + id[0].toUpperCase() + id.slice(1))]));
  const renderer = new THREE.WebGLRenderer({ antialias: true, alpha: false, powerPreference: "high-performance" });
  renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 2));
  renderer.setClearColor(0x05060c, 1);
  el.canvas.appendChild(renderer.domElement);
  const gl = renderer.getContext();
  const range = gl.getParameter(gl.ALIASED_POINT_SIZE_RANGE);
  const camera = new THREE.PerspectiveCamera(45, 1, 0.1, 100000);
  camera.position.set(0, 400, 400);
  const controls = new OrbitControls(camera, renderer.domElement);
  Object.assign(controls, { enableDamping: true, dampingFactor: 0.09, screenSpacePanning: false, zoomToCursor: true,
    maxPolarAngle: Math.PI * 0.47, minDistance: 0.5, maxDistance: 60000 });
  const start = areaPlace(rows, place);
  const s = {
    deps, el, rows, alive: true, renderer, camera, controls, scene: new THREE.Scene(), raf: 0,
    W: 1, H: 1, kCss: 1, timeBase: performance.now(), pv: new THREE.Matrix4(), p: { x: 0, y: 0, w: 1 },
    u: { uTime: { value: 0 }, uScale: { value: 1 }, uMaxPx: { value: range && range[1] ? range[1] : 256 } },
    shown: start.estates, pending: start.wing ? { wing: start.wing, room: start.room, flown: false } : null,
    gen: 0, abort: null, compiling: false, message: "", estates: [], extent: null, wingList: [],
    roomCap: 0, roomsFilled: 0, wingsCache: new Map(), wingCache: new Map(), wingQueue: [], applyQueue: [],
    wingInflight: 0, wingsSettled: 0, wingsTotal: 0, roomInflight: new Map(), layers: new Map(), pinned: null,
    floors: null, bridges: null, roomPoints: null, roomBridges: null, roomBridgesWing: null, ripples: null, rippleNext: 0,
    sel: null, hover: null, pointer: { x: 0, y: 0, dirty: false, inside: false }, down: null, fly: null,
    lastLod: 0, lodDirty: true, labelsDirty: true, labelPool: [], feedTimer: 0, cleanup: [],
    showKg: pressed(el.kg), showLattice: pressed(el.lattice), showCommunities: pressed(el.communities),
    showLabels: pressed(el.labelsToggle),
  };
  s.project = (x, y, z) => areaProject(s.pv.elements, s.W, s.H, x, y, z, s.p);
  s.pick = (x, y) => areaPick({ kCss: s.kCss, layers: s.layers.values(), wings: s.wingList }, s.project, x, y);
  areaControls(s);
  areaLegend(s);
  areaPointer(s);
  s.cleanup.push(deps.onEvent((ev) => areaLive(s, ev)));
  areaResize(s);
  areaLoadEstates(s);
  s.raf = requestAnimationFrame(() => areaFrame(s));
  return s;
}
