// The practice yard, in three looks:
//   (none)  its stone, iron and enamel, each vertex with its own rim, and with what glows or is painted on top
//   GLASS   what fades: the words on the murals and the rune in the bay
//   WAVE    the ring that runs out when the lodestone is seated (js/effects.js `wave`)
#ifdef WAVE
// iGlow.w = how far along it is, 0 to 1.
VARYING highp vec2 vCorner;
flat VARYING highp float vPhase;
#ifdef VERTEX
void main() {
  vCorner = aPos.xy;
  vPhase = iGlow.w;
  gl_Position = project(place(aPos));
}
#else
void main() {
  float r = length(vCorner), a = atan(vCorner.y, vCorner.x);
  float edge = r - (0.88 + 0.028 * sin(a * 5.0 + vPhase * 7.0) + 0.019 * sin(a * 9.0 - vPhase * 4.0));
  float front = exp(-pow(abs(edge) / 0.026, 2.0));
  float after = 0.34 * exp(-pow(abs(edge + 0.13) / 0.042, 2.0)) + 0.24 * exp(-pow(abs(edge + 0.05) / 0.095, 2.0));
  vec3 c = mix(vec3(0.514, 0.894, 0.906), vec3(1.0, 0.81, 0.36), 0.55 + 0.36 * front);
  color = vec4(c, (front + after) * pow(1.0 - vPhase, 1.4) * 0.82);
}
#endif

#elif defined(GLASS)
// aData0.x = which of the four strengths in look[0].
VARYING highp vec2 vUv;
flat VARYING mediump vec4 vColor;
#ifdef VERTEX
void main() {
  vUv = aUv;
  vColor = vec4(aColor.rgb, look[0][int(aData0.x)]);
  gl_Position = project(place(aPos));
}
#else
void main() {
  vec4 c = vColor * texture(uTex0, vUv);
  color = vec4(fogged(c.rgb), c.a);
}
#endif

#else
// aData0 = a film over the surface that isn't lit: colour and how much it hides; aData1 = rim, 1 if shade falls on it,
// 1 for the tablet. look[0].xy = which page the tablet shows.
VARYING highp vec3 vToEye;
VARYING highp vec4 vShadow;
VARYING highp vec2 vUv;
VARYING mediump vec3 vNormal;
VARYING mediump vec3 vLamp;
flat VARYING mediump vec3 vColor;
flat VARYING mediump vec4 vFilm;
flat VARYING mediump vec2 vHow;
#ifdef VERTEX
void main() {
  vec3 w = place(aPos);
  vToEye = eyePos() - w;
  vNormal = placeNormal(aNormal.xyz);
  vShadow = shadowCoord(w, vNormal);
  vUv = aUv + aData1.z * look[0].xy;
  vColor = aColor.rgb * iTint.rgb;
  vFilm = aData0;
  vHow = aData1.xy;
  vLamp = vColor * lamplight(w, vNormal, 1.0);
  gl_Position = project(w);
}
#else
void main() {
  vec3 film = vFilm.rgb * texture(uTex0, vUv).rgb;
  float lit = mix(1.0, sunlight(vShadow), vHow.y);
  vec3 c = paintToon(vColor, vLamp, normalize(vNormal), vToEye, lit, vHow.x);
  color = vec4(fogged(mix(c, film, vFilm.a)), 1.0);
}
#endif
#endif
