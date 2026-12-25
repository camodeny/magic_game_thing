// Moths on the verges of the causeways. They scatter upwards as someone passes (js/wonder.js `flutterBy`).
// aData0 = home, and the moth's number. look[0] = the player's head: were it the eye, each eye would see them elsewhere.
VARYING highp vec2 vWing;
flat VARYING vec3 vTint;

#ifdef VERTEX
void main() {
  float t = now(), i = aData0.w, a = t * 1.52 + i * 7.0;
  vec2 away = aData0.xz - look[0].xz;
  float d = length(away), lift = fadeOut(d, 0.72, 3.1);
  float size = (0.16 + 0.045 * cos(i * 31.0)) * fadeOut(d, 12.0, 16.0);
  vec3 at = aData0.xyz + vec3(0.42 * sin(a), 0.73 + 0.26 * cos(a * 1.43) + lift * 0.88 + 0.069 * sin(t * 7.0 + i), 0.49 * cos(a));
  at.x += lift * away.x * 0.2;
  // The wings fold about the spine.
  float beat = 0.57 + 0.73 * sin(t * 14.0 + at.x * 2.0);
  vec3 p = vec3(aPos.x * cos(beat), aPos.y, aPos.z + abs(aPos.x) * sin(beat));
  vWing = vec2(abs(aPos.x), aPos.y);
  vTint = aCopyTint.rgb;
  vec3 turn = vec3(-0.61 + 0.29 * sin(a), a * 0.69, 0.46 * sin(a * 1.8));
  gl_Position = size > 0.0 ? project(place(at + eulerYXZ(turn) * p * size)) : NOWHERE;
}
#else
void main() {
  float r = length(vWing), spot = min(length(vWing - vec2(0.49, 0.34)), length(vWing - vec2(0.31, -0.25)));
  float glow = 1.0 - smoothstep(0.0, 0.34, r) + smoothstep(0.62, 0.82, r) + 1.0 - smoothstep(0.063, 0.081, spot);
  glow += 0.26 * pow(0.5 + 0.5 * cos(17.0 * atan(vWing.y, vWing.x)), 6.0);
  color = vec4(mix(vTint, vec3(1.0, 1.0, 0.8), min(1.0, glow)), 1.0);
}
#endif
