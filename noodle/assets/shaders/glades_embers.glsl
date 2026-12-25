// A loose spiral of light around each glade's landmark. It widens and rises when a spell lands near (js/glades.js).
// aData0 = the ember's three angles and its share of the lift. aData1.x = glade.
// look[0] = how strongly each glade feels the last spell.
VARYING highp vec2 vCorner;
flat VARYING vec4 vColor;

#ifdef VERTEX
void main() {
  float t = now(), pulse = look[0][int(aData1.x)];
  float a = aData0.x + t * 0.36;
  float r = 2.9 + 1.2 * sin(aData0.y + t * 0.53) + pulse * 1.9;
  float h = 0.4 + 1.4 * (1.0 + sin(2.0 * a + t * 0.51)) + 0.49 * sin(aData0.z + t) + pulse * (1.0 + aData0.w * 0.6);
  vCorner = aPos.xy;
  vColor = vec4(aCopyTint.rgb, 0.76 + pulse * 0.24);
  gl_Position = project(facing(place(vec3(r * sin(a), h, r * cos(a))), aPos.xy, pointRadius(0.25 + 0.3 * pulse)));
}
#else
void main() { color = vec4(fogged(vColor.rgb), vColor.a * softDot(length(vCorner))); }
#endif
