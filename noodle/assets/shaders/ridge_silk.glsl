// The seeds of the seed heads: a thread each, and with SILK its parachute. js/ridge.js `scatter`, which placed each of them
// on the CPU. When a spell strikes, those on the windward side let go, right themselves, sail off and fade, and grow again.
// aData0 = which way it points and its phase, aData1 = length, delay, speed, and which head.
// look[0].x = seconds since the strike, look[1..6] = middle and radius of each head.
VARYING highp vec2 vUv;
VARYING mediump float vShade;

#ifdef VERTEX
void main() {
  vec3 dir = aData0.xyz;
  vec4 head = look[1 + int(aData1.w + 0.5)];
  float phase = aData0.w, u = dir.x < -0.53 ? 0.0 : max(0.0, look[0].x - aData1.y);
  // Grown again only after it has faded away.
  float fly = u < 4.15 ? u : 0.0, loose = fly > 0.0 ? smoothstep(0.0, 0.91, u) : 0.0;
  vec3 at = head.xyz + dir * head.w * 0.14
    + fly * vec3(aData1.z * 1.62, 0.49 + 0.33 * sin(phase), -1.03 + 0.82 * cos(phase))
    + loose * vec3(0.54 * sin(phase + u * 2.0) + dir.x, 0.64 + 0.3 * cos(u * 3.0 + phase) + dir.y * 0.62, dir.z);
  vec3 upright = normalize(vec3(0.37 * sin(phase + u * 3.0), 1.0, 0.29 * cos(phase + u * 2.0)));
  vec3 axis = normalize(mix(upright, dir, 1.0 - loose));
  float size = 1.0 - smoothstep(2.7, 4.12, u) + smoothstep(4.15, 5.46, u);
  vec3 s = aPos * (aData1.x * 2.6 * size * (1.0 - 0.48 * loose));
  // Turned the shortest way from upright to the axis.
  vec4 q = normalize(vec4(axis.z, 0.0, -axis.x, 1.0 + axis.y));
  gl_Position = project(place(at + s + 2.0 * cross(q.xyz, cross(q.xyz, s) + q.w * s)));
  vUv = aUv;
  vShade = 0.94 + 0.23 * dir.y;
}
#else
precision mediump float;
void main() {
#ifdef SILK
  vec4 silk = texture(uTex0, vUv);
  color = vec4(fogged(silk.rgb * vec3(1.0, 0.976, 0.894) * vShade), silk.a * 0.76);
#else
  color = vec4(fogged(vec3(1.0, 0.867, 0.627)), 1.0);
#endif
}
#endif
