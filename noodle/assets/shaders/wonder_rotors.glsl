// The sails of the windmills. aData0 = hub and size, aData1 = which way the mill faces, and the angle its sails start at.
VARYING vec3 vColor;

#ifdef VERTEX
void main() {
  vColor = aColor.rgb;
  gl_Position = project(place(aData0.xyz + rotY(aData1.x) * rotZ(aData1.y - now() * 0.74) * aPos * aData0.w));
}
#else
void main() { color = vec4(fogged(vColor), 1.0); }
#endif
