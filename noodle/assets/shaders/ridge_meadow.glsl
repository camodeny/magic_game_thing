// js/ridge.js `windMaterial` for the ground cover: cards of grass, poppies and daisies that sway, thin out with distance,
// and flatten in the ring of wind that runs out from a struck seed head.
// aData0 = where the card is rooted (x, z on the hill), its picture, and how far along its field it is, 0 to 1.
// look[0] = seconds since the strike, its x and z, and what the colours are multiplied by; [1] = how far each kind bends,
// w = how much of each field is drawn.
VARYING highp vec3 vUv;
VARYING mediump vec3 vTint;
VARYING mediump float vGust;

#ifdef VERTEX
void main() {
  vec2 root = aData0.xy, away = root - look[0].yz;
  float up = 1.0 - aUv.y, d = length(away), t = now(), bend = look[1][int(aData0.z + 0.5)];
  vGust = max(0.0, 1.0 - abs(d - look[0].x * 5.2) * 0.82);
  float wave = sin(t * 1.83 - dot(root, vec2(0.81, 0.36))), ripple = sin(t * 3.6 + dot(root, vec2(-1.34, 0.62)));
  vec3 p = aPos;
  p.xz += vGust * 0.27 * up * away / max(0.2, d) + vec2(1.0, 0.34) * (bend * up * up * (wave + 0.32 * ripple) * wind());
  vUv = vec3(aUv, aData0.z);
  vTint = aColor.rgb * look[0].w;
  gl_Position = aData0.w > look[1].w ? NOWHERE : project(place(p));
}
#else
precision mediump float;
void main() {
  vec4 card = texture(uTex0, vUv);
  if (card.a < 0.43) discard;
  // The picture is multiplied by its alpha. Undoing that gives the edges their own colour.
  color = vec4(fogged(card.rgb / card.a * vTint + vGust * vec3(0.41, 0.24, 0.055)), 1.0);
}
#endif
