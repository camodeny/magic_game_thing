// Shared constants: verbs and their colours, ring layout, practice-yard layout, scratch vectors.
const $ = (id) => document.getElementById(id);
const rand = (a, b) => a + Math.random() * (b - a);
const V3 = THREE.Vector3;
const UP = new V3(0, 1, 0);
const VERBS = ["Force", "Bind", "Shape", "Reveal", "Create", "Break"];
const VC = {
  Force: "#ff8a3d",
  Bind: "#4fc3ff",
  Shape: "#d9a35b",
  Reveal: "#f5e15a",
  Create: "#6ee08a",
  Break: "#ff4d6d",
};
const MOD_SLOTS = [0, 1, 5, 2, 4];
const SLOT_R = 0.115,
  SLOT_SIZE = 0.075,
  SELECT_R = 0.07,
  RING_DELAY = 0.18;
// Practice-yard layout, shared by the props and by the grass that keeps clear of them.
const LEDGE = { x: -6.5, z: -9.5 };
const PROP_SPOTS = {
  dummy: [
    [-2, -5],
    [0, -6.5],
    [2.2, -5],
    [-4.5, -7],
  ],
  crate: [
    [-3.5, -3],
    [-4.4, -3.6],
    [-3.2, -4.1],
    [4, -2.5],
    [4.8, -3.3],
  ],
  barrel: [
    [3.3, -4.6],
    [-1, -8.5],
  ],
};
let alwaysRings = false;
// Two-ring test, switched on from the launch panel (or ?rings=2 in the address) and remembered between visits:
// a second verb ring lies flat through the first, so pushing the hand away or pulling it toward you picks from
// six more slots. They are placeholders with no spells yet.
let FLAT_RING = new URLSearchParams(location.search).get("rings") === "2";
try {
  FLAT_RING = FLAT_RING || localStorage.getItem("runerings.tworings") === "1";
} catch (e) {}
const FLAT_SLOTS = ["Away", "Right far", "Right near", "Toward", "Left near", "Left far"];
const FLAT_COLOR = "#b9a4ff";
const tv1 = new V3(),
  tv2 = new V3(),
  tq = new THREE.Quaternion();
