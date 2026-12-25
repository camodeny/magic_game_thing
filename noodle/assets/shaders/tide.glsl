// The Moon Tide (js/tide.js), in three looks:
//   WHALE  the visitors, and the whale that is always out there
//   GORGE  the landscape seen through the gate in the sky
//   AIR    everything that adds light: ribbons of wind, glitter, the gate's haze and spark, crowns, wakes
// WHALE and GORGE: look[0..2] world to gate; [3] seconds since the tide began, how far the gate is open, how warm the sky is.
// AIR: look[0] seconds, warmth, whether there are wakes; [1 + 2i] glow i: place and radius, then its strength;
// [11..] the wakes, 73 points each: place and half width.

/// Where the edge of the opening is: above 1 is outside. `p` is on the plane of the gate.
float openingRadius(vec2 p, float open, float t) {
  vec2 q = p / vec2(8.48, 6.42);
  float a = atan(q.y, q.x);
  float edge = 1.0 + 0.055 * sin(3.0 * a + t * 0.24) + 0.024 * sin(7.0 * a - t * 0.38) + 0.009 * cos(13.0 * a + t * 0.52);
  return length(q) / (max(0.0001, open) * edge);
}
#ifndef AIR
vec3 gateWay(vec3 d) { return vec3(dot(look[0].xyz, d), dot(look[1].xyz, d), dot(look[2].xyz, d)); }
vec3 toGate(vec3 p) { return gateWay(p) + vec3(look[0].w, look[1].w, look[2].w); }
#ifndef VERTEX
/// js/sky.js `skyPaint`: what the dome shows this way.
vec3 skyPaint(vec3 d) {
  float u = 1.0 - abs(mod(atan(d.x, -d.z) / PI + 0.655, 2.0) - 1.0), v = 0.283 + 0.91 * asin(clamp(d.y, -1.0, 1.0));
  vec3 sky = mix(textureLod(uTex0, vec2(u, clamp(1.0 - v, 0.0, 1.0)), 0.0).rgb, vec3(0.14, 0.426, 0.76), smoothstep(0.89, 1.0, v));
  sky = mix(vec3(0.69, 0.79, 0.82), sky, smoothstep(-0.06, 0.14, v));
  float s = max(dot(d, sunDir.xyz), 0.0);
  sky += vec3(1.0, 0.83, 0.55) * (0.44 * pow(s, 10.0) + pow(s, 380.0));
  return mix(sky, sky * vec3(1.08, 0.97, 0.84) + vec3(0.08, 0.034, 0.01), look[3].z * 0.8);
}
#endif
#endif

#ifdef WHALE
// aData0.x = 0 skin, 1 fin, 2 eyes and jewels, in their own colour. iGlow.w = 1 for the whale that has nothing to do with the
// tide: it keeps its own time, and no gate cuts it off.
VARYING vec3 vPaint;        // where on the whale
VARYING vec3 vNormal;       // as the eye sees it, like the light it is painted with
VARYING vec3 vToEye;
VARYING vec3 vRay;          // the same in the world, from the eye
VARYING vec3 vSight;        // where the line of sight crosses the gate, and how far behind it this is (below 0)
VARYING vec2 vUv;
flat VARYING vec3 vColor;
flat VARYING vec2 vKind;    // aData0.x, and its clock

#ifdef VERTEX
/// The wave along the spine starts behind the shoulders.
vec3 flex(vec3 p, float t) {
  float tail = smoothstep(0.0, 5.4, -p.x);
  p.y += tail * (1.04 * sin(t * 2.15 + p.x * 0.79) + 0.35);
  p.z += tail * 0.28 * cos(t * 1.8 + p.x * 0.74);
  return p;
}
vec3 seen(vec3 v) { return vec3(dot(v, eyeRight()), dot(v, eyeUp()), dot(v, eyeBack())); }

void main() {
  float kind = aData0.x, t = iGlow.w > 0.5 ? 10.0 + now() * 0.39 : look[3].x;
  vec3 p = aPos;
  if (kind == 1.0 && p.x > -3.4) {
    // The front fins have a stroke of their own.
    float a = 0.31 * sin(t * 1.74 - aUv.x * 1.55) - 0.47, span = abs(p.z) - 1.0;
    p.y += span * sin(a);
    p.z = sign(p.z) * (1.0 + span * cos(a));
  }
  if (kind < 2.0) p = flex(p, t);
  vec3 w = place(p), from = eyePos();
  vPaint = aPos;
  vNormal = seen(placeNormal(aNormal.xyz));
  vToEye = seen(from - w);
  vRay = w - from;
  vUv = aUv;
  vColor = aColor.rgb;
  vKind = vec2(kind, t);
  vSight = vec3(0.0);
  gl_Position = project(w);
  if (t > 7.7) return;
  // Each eye looks through the opening for itself. What swims behind it keeps a thin slice of depth in front of the painted
  // gorge, in the right order, so that fins, eyes and crowns sort properly.
  vec3 eyeAt = toGate(from), delta = gateWay(w - from);
  float depth = eyeAt.z + delta.z;
  if (eyeAt.z <= 0.0 || delta.z >= -0.001) return;
  vSight = vec3(eyeAt.xy - eyeAt.z / delta.z * delta.xy, depth);
  if (depth < 1.0) {
    float k = (eyeAt.z - 1.0 / (2.0 - depth)) / -delta.z;
    vec4 squeezed = project(from + (w - from) * k);
    gl_Position.z = gl_Position.w * squeezed.z / squeezed.w;
  }
}
#else
/// Fade into the colour of the clouds along each line of sight. The nearer swimmers keep their markings.
vec3 aerial(vec3 c) {
  vec3 air = mix(vec3(0.46, 0.70, 0.94), skyPaint(normalize(vRay)), 0.51);
  float depth = max(0.0, -vSight.z);
  air = mix(air, vec3(1.0, 0.86, 0.68), smoothstep(0.0, 14.0, depth));
  return mix(c, air, 1.0 - exp(-length(vRay) * 0.0104 - depth * 0.011));
}
vec3 skin(float t) {
  vec3 n = normalize(vNormal);
  float rim = pow(1.0 - abs(dot(n, normalize(vToEye))), 2.1);
  float x = vPaint.x, y = vPaint.y, h = atan(y, abs(vPaint.z) + 0.0001);
  float l = 0.5 + 0.5 * dot(n, normalize(vec3(-0.4, 0.83, 0.37)));
  vec3 c = mix(vec3(0.11, 0.21, 0.33), vec3(0.27, 0.43, 0.55), smoothstep(0.0, 1.6, y));
  float w = h + 0.12 * sin(2.0 * x + 1.4 * h) + 0.07 * sin(4.0 * x + h);
  c = mix(c, vec3(0.41, 0.56, 0.62), 0.74 * exp(-4.0 * abs(w - 0.31)));
  float jaw = h + 0.33 + 0.072 * cos(x * 1.26) - 0.34 * smoothstep(2.8, 4.46, x);
  float pleat = 0.5 + 0.5 * cos(38.0 * jaw + 2.0 * sin(x * 0.9));
  vec3 belly = mix(vec3(0.49, 0.55, 0.61), vec3(1.0, 0.95, 0.81), 0.48 + 0.28 * pleat + 0.23 * l);
  c = mix(c, belly, 1.0 - smoothstep(-0.035, 0.03, jaw));
  // Broken brush marks follow the curve of the back.
  vec2 daub = vec2(x * 5.0, h * 13.0);
  daub.y += sin(daub.x * 0.53) + sin(daub.x * 0.81 + daub.y * 0.31);
  float grain = hash(floor(daub)) + 0.5 * hash(floor(daub * 2.7));
  c += smoothstep(-0.45, 0.17, h) * (0.26 * grain - 0.124);
  c += 0.13 * max(0.0, sin(3.0 * x + sin(7.0 * h))) * grain;
  c *= 0.66 + 0.4 * l;
  vec3 honey = vec3(1.0, 0.79, 0.38);
  c *= 1.0 - 0.64 * exp(-50.0 * abs(jaw)) * smoothstep(2.0, 3.0, x);
  float pupil = length(vec2(x - 2.99, y + 0.14));
  c = mix(c, vec3(0.035, 0.072, 0.12), 1.0 - smoothstep(0.073, 0.109, pupil));
  c += honey * 0.6 * exp(-80.0 * abs(pupil - 0.115));
  // Gold filigree and a field of glowing plankton across the back.
  float line = h - 0.27 - 0.24 * sin(x * 1.63 + 0.4), band = smoothstep(0.0, 0.18, h) * smoothstep(0.0, 0.5, 2.2 - x);
  c += 0.18 * band * (honey * exp(-60.0 * abs(line)) + 0.38 * vec3(0.4, 1.0, 1.0) * exp(-52.0 * abs(line - 0.09)));
  vec2 uv = vec2(x * 6.0, h * 8.0), id = floor(uv);
  float r = hash(id);
  float dots = 1.0 - smoothstep(0.025, 0.085 + 0.09 * r, length(fract(uv) - 0.2 - 0.6 * vec2(r, hash(id + 9.0))));
  c += 0.62 * smoothstep(-0.17, 0.12, h) * dots * (0.3 + 0.7 * r) * (0.78 + 0.22 * sin(t * 3.0 + r * 30.0)) * vec3(0.8, 1.0, 1.0);
  return aerial(c + rim * vec3(0.27, 0.31, 0.32));
}
vec3 fin() {
  float v = vUv.y, rib = 0.5 + 0.5 * cos(53.0 * v + 3.0 * sin(vUv.x * 3.0));
  vec3 c = mix(vec3(0.13, 0.23, 0.35), vec3(0.4, 0.55, 0.66), vUv.x);
  c = mix(c, vec3(0.96, 0.89, 0.72), smoothstep(0.54, 1.0, v));
  c += 0.19 * pow(rib, 6.0) * vUv.x;
  return aerial(c + vec3(0.23, 0.19, 0.13) * (1.0 - smoothstep(0.01, 0.05, min(v, 1.0 - v))));
}
void main() {
  if (vSight.z < 0.0 && openingRadius(vSight.xy, look[3].y, vKind.y) > 1.0) discard;
  color = vec4(vKind.x < 0.5 ? skin(vKind.y) : vKind.x < 1.5 ? fin() : vColor, 1.0);
}
#endif
#endif

#ifdef GORGE
// Only the opening grows: mountains, falls and whales keep their size as the gap widens.
VARYING vec3 vRay;     // from the eye, in the gate's frame
VARYING vec3 vWorld;   // and in the world
VARYING vec3 vEye;
VARYING vec2 vUv;

#ifdef VERTEX
void main() {
  vEye = toGate(eyePos());
  vRay = aPos - vEye;
  vWorld = place(aPos) - eyePos();
  vUv = (aUv - 0.5) * 1.44 + 0.5;
  // Drawn in the plane of the gate: behind the visitors, but in front of far scenery. Scaling by the distance keeps the
  // painting's own perspective.
  gl_Position = project(place(vEye - vRay * (vEye.z / vRay.z))) * (vRay.z / -max(vEye.z, 0.001));
}
#else
void main() {
  float t = look[3].x;
  vec2 uv = vUv;
  vec3 rock = texture(uTex1, vec2(uv.x, 1.0 - uv.y)).rgb;
  float rim = openingRadius(vEye.xy - vRay.xy * (vEye.z / vRay.z), look[3].y, t);
  if (rim > 1.0 || vEye.z <= 0.0) discard;
  // Light on the spray of the two painted waterfalls.
  float ribbon = 1.0 - smoothstep(0.004, 0.021, abs(uv.x - (0.314 - 0.066 * uv.y)));
  float spray = ribbon * smoothstep(0.29, 0.49, uv.y) * (1.0 - smoothstep(0.66, 0.69, uv.y));
  float glint = sin(uv.y * 113.0 + uv.x * 52.0 + t * 7.0) * sin(uv.x * 385.0 + uv.y * 32.0 + t * 3.0);
  rock += vec3(0.14, 0.17, 0.18) * spray * (0.55 + 0.45 * glint);
  float margin = max(abs(uv.x - 0.5), abs(uv.y - 0.5)), mist = smoothstep(0.74, 1.0, rim);
  vec3 c = mix(rock, skyPaint(normalize(vWorld)), max(mist, smoothstep(0.45, 0.5, margin)));
  c += vec3(1.0, 0.73, 0.36) * (0.11 * exp(-abs(rim - 0.89) * 40.0) + 0.065 * sin(mist * PI));
  color = vec4(c, 1.0);
}
#endif
#endif

#ifdef AIR
// aData0.x = 0 wind, 1 glitter, 2 a glow (y = which), 3 a wake (y = which point).
VARYING vec2 vUv;
flat VARYING vec4 vColor;
flat VARYING float vKind;

#ifdef VERTEX
void main() {
  float t = look[0].x, warm = look[0].y;
  int i = int(aData0.y);
  vUv = aUv;
  vKind = aData0.x;
  vColor = vec4(aColor.rgb, warm);
  if (vKind < 0.5) {
    vec3 p = aPos;
    p.y += sin(p.x * 0.19 + t * 0.8) * 2.8 + sin(p.x * 0.47 - t * 0.62) * 1.15;
    gl_Position = project(place(p));
  } else if (vKind < 1.5) {
    // Pollen rises from the ground, then streams behind the whales.
    float u = aPos.x, v = aPos.y, h = aPos.z, p = fract(u + t * 0.11), a = 6.283 * v + p * 3.0;
    vec3 at = vec3(24.0 * (v - 0.5), p * 17.0 - 1.0, -2.0 - h * 21.0);
    if (h < 0.57) {
      float r = (0.35 + 5.2 * smoothstep(0.0, 1.0, p)) * (0.82 + 0.27 * h);
      at = vec3(-6.0 * p + r * cos(a), 10.0 * p + r * sin(a), -4.0 - 18.0 * p);
    }
    vColor = vec4(mix(vec3(1.0, 0.69, 0.25), vec3(1.0, 0.96, 0.71), v), 0.43 * warm * sin(p * PI) * (0.63 + 0.37 * sin(t * 4.0 + u * 73.0)));
    at = place(at);
    // three.js measured these in pixels.
    float pixels = clamp((30.0 + 80.0 * h) / dot(eyePos() - at, eyeBack()), 2.0, 28.0);
    gl_Position = project(at);
    gl_Position.xy += aUv * pixels / pictureSize() * gl_Position.w;
  } else if (vKind < 2.5) {
    vec4 glow = look[1 + 2 * i];
    vColor.a = look[2 + 2 * i].x;
    gl_Position = vColor.a > 0.0 ? project(facing(place(glow.xyz), aUv, glow.w)) : NOWHERE;
  } else {
    vec4 tip = look[11 + i];
    gl_Position = look[0].z > 0.5 ? project(place(tip.xyz + vec3(0.0, tip.w * (aUv.y * 2.0 - 1.0), 0.0))) : NOWHERE;
  }
}
#else
void main() {
  float t = look[0].x;
  vec2 q = vUv;
  color = vColor;
  if (vKind < 0.5) {
    // Long, broken streaks of gold sweep out with the breeze.
    float a = q.x * 15.0 - t * 0.69, v = q.y - 0.22 - 0.032 * sin(a) - 0.015 * sin(2.7 * a + t);
    float wisp = exp(-abs(v) * 22.0) + 0.49 * exp(-abs(v + 0.06 * sin(a * 1.6 + t)) * 97.0);
    color.a *= wisp * smoothstep(0.0, 0.58, 0.46 + 0.54 * cos(a * 0.79)) * 0.18 * smoothstep(0.0, 0.17, min(q.x, 1.0 - q.x));
  } else if (vKind < 1.5) {
    color.a *= max(0.0, 1.0 - length(q)) * (0.47 + exp(-29.0 * abs(q.x * q.y)));
  } else if (vKind < 2.5) {
    color.a *= softDot(length(q));
  } else {
    float v = q.y * 2.0 - 1.0;
    float line = exp(-abs(v) * 18.0) + 0.4 * exp(-abs(v - 0.46 * sin(q.x * 17.0 + t * 3.0)) * 32.0);
    vec3 mist = mix(vec3(1.0, 0.89, 0.62), vec3(0.81, 0.79, 0.54), q.x) * 0.42 * exp(-v * v * 5.0);
    color = vec4(mist + vec3(1.0, 0.88, 0.52) * line, pow(max(1.0 - q.x, 0.0), 1.4));
  }
}
#endif
#endif
