// Falling petals and gold pollen (js/spirits.js `flurry`, `pollen`): one swarm of hexagons. Petals cover what is behind
// them. Pollen writes 0 for alpha, which adds light.
// aData0 = where it starts and how fast it falls; aData1 = kind (0 petal, 1 pollen) and its number.
// look[0] the player's head; [1] their feet; [2] the last spell, w = 1 when it lands and 0 three seconds later.
VARYING highp vec2 vCorner;
flat VARYING mediump vec4 vColor;   // a = how much it covers

#ifdef VERTEX
float around(float n, float middle) { return n - 32.0 * floor((n - middle + 16.0) / 32.0); }

void main() {
  float t = now(), i = aData1.y;
  vec3 seed = aData0.xyz;
  // Round dots have to fit inside the hexagon.
  vCorner = aPos.xy * 1.1547;
  vColor = vec4(aCopyTint.rgb, 1.0 - aData1.x);
  if (aData1.x < 0.5) {
    // They wrap round the player, so that they drift through the outer gardens too.
    float a = t * aData0.w + i;
    vec3 p = vec3(around(seed.x + 1.84 * sin(a * 0.7), look[0].x),
                  mod(seed.y + 10.0 - mod(t * aData0.w, 10.0), 10.0) + look[1].y,
                  around(seed.z + cos(a), look[0].z));
    // A spell blows them up.
    p.y += sin(PI * look[2].w) * max(5.0 - distance(p, look[2].xyz), 0.0) * 0.63;
    vCorner = vec2(0.0);
    gl_Position = project(p + eulerXYZ(vec3(a, 2.0 * a, i)) * vec3(aPos.xy * vec2(0.047, 0.023), 0.0));
  } else {
    vec3 drift = vec3(cos(t + i), sin(t * 0.8 + i) * 0.28, sin(i + t * 0.5));
    gl_Position = project(facing(seed * vec3(1.0, 0.5, 1.0) + drift + look[1].xyz, vCorner, pointRadius(0.075)));
  }
}
#else
void main() {
  color = vec4(fogged(vColor.rgb) * softDot(length(vCorner)), vColor.a);
}
#endif
