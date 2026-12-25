// The landmarks that move: Starfall Court's astrolabe, Bellwood's bells, the ripples of Lotus Spring. Each piece turns
// about a pivot, so all the pieces of a glade are one mesh (js/glades.js `motions`).
// aData0 = pivot, yaw. aData1 = kind, glade, and two numbers: speed and tilt of a ring, phase of a bell.
// look[0] = how strongly each glade feels the last spell.
VARYING vec3 vColor;
VARYING vec3 vNormal;
VARYING highp vec3 vToEye;
flat VARYING float vToon;

#ifdef VERTEX
void main() {
  float t = now(), pulse = look[0][int(aData1.y)];
  mat3 turn;
  vec3 p = aPos;
  if (aData1.x < 0.5) {
    turn = eulerYXZ(vec3(aData1.w, aData0.w + aData1.z * t, t * 0.13));
    p *= 1.0 + pulse * 0.17;
  } else {
    turn = rotY(aData0.w) * rotZ((0.035 + pulse * 0.55) * sin(t * 3.6 - aData1.z));
  }
  vec3 w = place(aData0.xyz + turn * p);
  vColor = aColor.rgb;
  vNormal = turn * aNormal.xyz;
  vToEye = eyePos() - w;
  vToon = float(aData1.x > 1.5);
  gl_Position = project(w);
}
#else
void main() {
  vec3 n = normalize(vNormal), c = vColor;
  // Shade never fell on the bells.
  if (vToon > 0.5) c = paintToon(c, vec3(0.0), gl_FrontFacing ? n : -n, vToEye, 1.0, 0.32);
  color = vec4(fogged(c), 1.0);
}
#endif
