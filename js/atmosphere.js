// Shared daylight palette for the sky, fog, sunlight and water.
const daylight = {
  sunOffset: new V3(-16, 12, -38),
  sunColor: 0xffd5a1,
  fogColor: 0xcfbfb5,
  skyTop: new THREE.Color(0x365c94),
  skyHorizon: new THREE.Color(0xe6bda6),
  skyGlow: new THREE.Color(0xffca90),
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
  return mix(color, skyGlow, pow(towardSun, 9.0) * 0.68);
}
`;
