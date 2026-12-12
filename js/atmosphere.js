// Shared daylight palette for the sky, fog, sunlight and water.
const daylight = {
  sunOffset: new V3(17, 14, -38),
  sunColor: 0xffbc85,
  fogColor: 0xa492b8,
  skyTop: new THREE.Color(0x111639),
  skyHorizon: new THREE.Color(0xf5a28f),
  skyGlow: new THREE.Color(0xffb479),
};
const daylightUniforms = {
  sunDirection: { value: daylight.sunOffset.clone().normalize() },
  skyTop: { value: daylight.skyTop },
  skyHorizon: { value: daylight.skyHorizon },
  skyGlow: { value: daylight.skyGlow },
};
const daylightGLSL = `
uniform vec3 sunDirection, skyTop, skyHorizon, skyGlow;
vec3 daylightSky(vec3 direction) {
  float height = clamp(direction.y, 0.0, 1.0);
  float towardSun = max(0.0, dot(direction, sunDirection));
  vec3 color = mix(skyHorizon, skyTop, smoothstep(0.0, 0.65, sqrt(height)));
  return mix(color, skyGlow, pow(towardSun, 21.0) * 0.83);
}
`;
