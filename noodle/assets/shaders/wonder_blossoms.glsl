// Blossoms that open where someone has just walked, rise a little and fade (js/wonder.js `walk`).
// look[i] = where blossom i opened, and when. aData2 = its number, and a random one for its size.
VARYING vec3 vColor;

#ifdef VERTEX
void main() {
  vec4 print = look[int(aData2.x)];
  float t = now(), age = t - print.w;
  float size = mix(0.61, 1.12, aData2.y) * smoothstep(0.0, 0.28, age) * fadeOut(age, 1.24, 2.65);
  vec3 turn = vec3(age * 0.37, age * 0.86, 0.23 * sin(t * 3.0 + print.x));
  vColor = aColor.rgb;
  gl_Position = size > 0.0 ? project(place(print.xyz + vec3(0.0, 0.05 + age * 0.18, 0.0) + eulerXYZ(turn) * aPos * size)) : NOWHERE;
}
#else
void main() { color = vec4(fogged(vColor), 1.0); }
#endif
