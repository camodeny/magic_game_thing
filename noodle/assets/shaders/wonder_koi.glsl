// Lantern koi, and with SPARKS the gold trail behind each (js/wonder.js `swim`, `fishMat`, `motes`).
// aData0 = middle of the school and radius of its circle. aData1 = school, fish, size, spark.
#ifdef SPARKS
VARYING highp vec2 vCorner;
#else
VARYING vec3 vColor;
VARYING highp vec3 vAt;
#endif

#ifdef VERTEX
void main() {
  float t = now(), i = aData1.x, j = aData1.y;
  vec3 middle = aData0.xyz;
  float a = t * 0.31 + i * 1.42 - 0.91 - j * 0.235;
  float r = aData0.w + 0.53 * sin(j * 5.0) + 0.47 * cos(2.0 * a);
  float h = middle.y + 0.81 * sin(3.0 * a + i) + 0.34 * cos(t * 1.6 - j) + 0.48 * sin(j * 2.0);
  float size = aData1.z * fadeOut(distance(eyePos().xz, middle.xz), 25.0, 32.0);
#ifdef SPARKS
  float k = aData1.w, f = fract(k / 16.0 + t * 0.67), b = a - (1.28 + f * 2.4) * size / r;
  vec3 p = vec3(middle.x + sin(b) * r + 0.23 * sin(51.0 * k + t), h + 0.26 * cos(k * 27.0 + t) + f * 0.39,
                middle.z - cos(b) * r + 0.21 * sin(k * 9.0 + t));
  vCorner = aPos.xy;
  gl_Position = size > 0.0 ? project(facing(place(p), aPos.xy, pointRadius(0.12))) : NOWHERE;
#else
  vec3 at = vec3(middle.x + sin(a) * r, h, middle.z - cos(a) * r), v = aPos;
  // The spine bends more and more from the gills to the long tail.
  float wave = t * 4.9 + at.x * 0.41, tail = 1.0 - smoothstep(-1.65, 0.38, aPos.x);
  v.z += tail * 0.43 * sin(wave + 3.4 * v.x);
  v.y += tail * 0.09 * sin(wave + v.x * 4.0);
  if (abs(aPos.z) > 0.39) v.y += 0.14 * sin(wave * 1.2);
  float pitch = 0.29 * cos(3.0 * a + i) - 0.11 * sin(t * 1.6 - j);
  vColor = aColor.rgb;
  vAt = aPos;
  gl_Position = project(place(at + rotY(-a) * rotZ(pitch) * rotX(0.21 * sin(t * 1.4 + j)) * v * size));
#endif
}
#elif defined(SPARKS)
void main() { color = vec4(fogged(vec3(1.0, 0.8118, 0.4392)), softDot(length(vCorner))); }
#else
void main() {
  highp vec3 p = vAt;
  vec3 c = vColor;
  if (vColor.g > 0.68 && vColor.b > 0.54 && p.x < 0.83) {
    float mark = sin(p.x * 8.0 + p.y * 4.0) + 0.56 * sin(11.0 * p.z + 4.0 * p.x) + 0.31 * cos(18.0 * p.y);
    c = mix(c, vec3(1.0, 0.29, 0.19), smoothstep(0.33, 0.43, mark + p.y * 0.8));
    c += vec3(0.35, 0.25, 0.08) * pow(0.5 + 0.5 * sin(37.0 * p.x + sin(41.0 * p.y) - now()), 8.0);
  }
  if (p.x < -0.87) c += vec3(0.2, 0.21, 0.13) * sin(38.0 * p.y + 6.0 * p.x);
  color = vec4(c, 1.0);
}
#endif
