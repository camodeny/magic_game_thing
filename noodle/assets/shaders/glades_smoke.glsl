// Seven puffs over every chimney, rising, spreading and fading (js/glades.js `chimneySmoke`).
// aData0 = the top of the chimney, and the puff's head start.
VARYING highp vec2 vCorner;
flat VARYING float vStrength;

#ifdef VERTEX
void main() {
  float t = now(), age = fract(t * 0.29 + aData0.w), x = aData0.x;
  vec3 p = place(aData0.xyz + vec3(age * (0.69 + 0.37 * sin(t + x + age * 5.0)), age * 2.76, 0.36 * age * cos(t * 1.4 + aData0.w * 7.0)));
  float depth = dot(eyePos() - p, eyeBack());
  // three.js sized it in pixels.
  float pixels = clamp((45.0 + 240.0 * age) * eyeZoom() / max(0.1, depth), 1.0, 140.0);
  vCorner = aPos.xy;
  vStrength = 0.36 * (1.0 - age) * smoothstep(0.0, 0.09, age) * (1.0 - smoothstep(22.0, 48.0, depth));
  gl_Position = vStrength > 0.0 ? project(facing(p, aPos.xy, pixels * depth / (eyeZoom() * pictureSize().y))) : NOWHERE;
}
#else
void main() { color = vec4(1.0, 0.81, 0.85, vStrength * (1.0 - smoothstep(0.16, 0.5, length(vCorner) * 0.5))); }
#endif
