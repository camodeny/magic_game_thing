// A lantern hare (js/spirits.js): breathing, and looking a little about it. Its light is painted in.
// iGlow.w = which hare, so that no two breathe in step.
VARYING mediump vec3 vColor;

#ifdef VERTEX
void main() {
  float a = now() * 1.57 + iGlow.w * 2.4;
  vec3 p = rotY(0.14 * sin(a * 0.44)) * aPos;
  p.y *= 1.0 + 0.015 * sin(a * 2.0);
  vColor = aColor.rgb * iTint.rgb;
  gl_Position = project(place(p));
}
#else
void main() { color = vec4(fogged(vColor), 1.0); }
#endif
