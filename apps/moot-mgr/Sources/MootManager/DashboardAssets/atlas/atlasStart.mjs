import * as THREE from "three";
import { OrbitControls } from "/OrbitControls.js";
import { AtlasRoomBudget } from "./AtlasRoomBudget.mjs";
import { atlasConfig } from "./atlasConfig.mjs";
import { atlasControls } from "./atlasControls.mjs";
import { atlasEncoding } from "./atlasEncoding.mjs";
import { atlasHex } from "./atlasHex.mjs";
import { atlasLegend } from "./atlasLegend.mjs";
import { atlasLive } from "./atlasLive.mjs";
import { atlasPointer } from "./atlasPointer.mjs";
import { atlasRebuild } from "./atlasRebuild.mjs";
import { atlasResize } from "./atlasResize.mjs";
import { atlasScene } from "./atlasScene.mjs";
import { atlasWake } from "./atlasWake.mjs";

const IDS = ["stage", "canvas", "labels", "crumbs", "inspector", "legend", "feed", "feedHead", "status", "tip",
  "estates", "colourBy", "lattice", "bridges", "sizeMode", "up", "reset", "coverage"];
const vec3 = (hex) => new THREE.Vector3(...atlasHex(hex));

// Starts one atlas run in deps.root over the estate rows of GET
// /api/topology/estates, at place (null: the primary estate). The selection is
// the place's estates that are hosted, else the primary. Returns the run.
export function atlasStart(deps, estates, place) {
  const el = Object.fromEntries(IDS.map((id) => [id, deps.root.querySelector("#atlas" + id[0].toUpperCase() + id.slice(1))]));
  const renderer = new THREE.WebGLRenderer({ antialias: true, powerPreference: "high-performance" });
  renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 2));
  renderer.setClearColor(atlasConfig.bg, 1);
  el.canvas.appendChild(renderer.domElement);
  const camera = new THREE.PerspectiveCamera(atlasConfig.fov, 1, 0.5, 4000);
  const controls = new OrbitControls(camera, renderer.domElement);
  Object.assign(controls, { enableDamping: true, dampingFactor: 0.12, screenSpacePanning: false, zoomToCursor: true,
    minPolarAngle: 5 * Math.PI / 180, maxPolarAngle: 80 * Math.PI / 180, minDistance: 0.15, maxDistance: 900 });
  const u = {
    uTime: { value: 0 }, uFogColor: { value: new THREE.Vector3(...atlasConfig.bgRgb) }, uFog: { value: new THREE.Vector2(200, 900) },
    uViewport: { value: new THREE.Vector2(1, 1) }, uPixelRatio: { value: renderer.getPixelRatio() }, uScale: { value: 1 },
    uElevated: { value: vec3(atlasEncoding.sensitivity.elevated) }, uRestricted: { value: vec3(atlasEncoding.sensitivity.restricted) },
    uSecret: { value: vec3(atlasEncoding.sensitivity.secret) }, uContested: { value: vec3(atlasEncoding.contested) },
    uRing: { value: vec3(atlasEncoding.edgeType.kgFact) },
    uKindMask: { value: (1 << atlasEncoding.tunnelKind.length) - 1 }, uLifeMask: { value: (1 << atlasEncoding.lifecycle.length) - 1 },
    uContestedOnly: { value: 0 }, uRingLife: { value: atlasConfig.ringS },
  };
  const hosted = new Set(estates.map((e) => e.id));
  const picked = place ? place.estates.filter((id) => hosted.has(id)) : [];
  const a = {
    deps, el, alive: true, t0: performance.now(), estates, renderer, camera, controls, u,
    scene: new THREE.Scene(), raf: 0, compiled: false, dirty: true,
    selected: picked.length ? picked : [(estates.find((e) => e.primary) || estates[0]).id],
    pending: place && place.wing ? { wing: place.wing, room: place.room } : null,
    islands: new Map(), sizeMode: "true", colourMode: el.colourBy.value,
    lattice: el.lattice.getAttribute("aria-pressed") === "true", bridges: el.bridges.getAttribute("aria-pressed") !== "false",
    wingQueue: [], applyQueue: [], inflight: 0, failures: 0, roomsLoaded: 0, wingsLoaded: 0, roomsDone: false,
    budget: new AtlasRoomBudget(atlasConfig.roomBudget), openRooms: new Set(), drawersLoaded: 0, contested: 0,
    communityCounts: new Map(), focused: null, sel: null, hover: null, maxTop: 1, animUntil: 0, fly: null,
    labelsDirty: true, labelsAt: 0, pointer: null, pointerDirty: false, down: null, dragged: false, autoTimer: 0,
    wasMoving: false, camMoved: false, notLoaded: 0, elsewhere: 0, generation: 0, width: 1, height: 1,
    raycaster: new THREE.Raycaster(), tmp: new THREE.Vector3(), ndc: new THREE.Vector2(), proj: [0, 0, 0],
    labelPool: [], afterRender: [], cleanup: [],
  };
  atlasScene(a);
  atlasControls(a);
  atlasLegend(a);
  atlasPointer(a);
  a.cleanup.push(deps.onEvent((ev) => atlasLive(a, ev)));
  el.sizeMode.textContent = "size: " + a.sizeMode;
  atlasResize(a);
  atlasRebuild(a);
  // Compile every program before the first frame so no draw compiles a shader synchronously (a long task).
  const ready = () => {
    a.compiled = true;
    atlasWake(a);
  };
  renderer.compileAsync(a.scene, camera).then(ready, ready);
  return a;
}
