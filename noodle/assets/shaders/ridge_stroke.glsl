// js/ridge.js `pigment`: stones, bark and leaves, Lambert with a brush grain painted on from three sides.
// Like three.js r128, the light is worked out for each corner, once for each side of the surface.
// aColor.a: 1 with grain, 0 without (stems and cores). Everything is in the hill's own space.
VARYING highp vec3 vBrush;
VARYING mediump vec4 vColor;
VARYING mediump vec3 vLight;   // how far up it faces; sun on the front, sun on the back
VARYING highp vec4 vShadow;

#ifdef VERTEX
void main() {
  vec3 w = place(aPos), n = placeNormal(aNormal.xyz);
  float sun = dot(n, sunDir.xyz);
  vBrush = aPos;
  vColor = aColor;
  vLight = vec3(n.y, max(sun, 0.0), max(-sun, 0.0));
  vShadow = shadowCoord(w, n);
  gl_Position = project(w);
}
#else
precision mediump float;
void main() {
  highp vec3 across = abs(cross(dFdx(vBrush), dFdy(vBrush)));
  // 0.000001 is more than a pixel right in front of you covers, so the grain darkens there, as it did in three.js.
  vec3 side = across / max(0.000001, across.x + across.y + across.z);
  highp vec3 p = vBrush * 0.49;
  float grain = dot(side, vec3(texture(uTex0, vec2(p.z, -p.y)).g, texture(uTex0, vec2(p.x, -p.z)).g, texture(uTex0, vec2(p.x, -p.y)).g));
  vec3 c = vColor.rgb * mix(1.0, clamp(1.09 + 1.06 * (grain - 0.71), 0.76, 1.29), vColor.a);
  float up = gl_FrontFacing ? vLight.x : -vLight.x, sun = gl_FrontFacing ? vLight.y : vLight.z;
  vec3 light = mix(paintGround.rgb, paintSky.rgb, 0.5 * up + 0.5) + paintSun.rgb * (sun * sunlight(vShadow));
  color = vec4(fogged(c * light), 1.0);
}
#endif
