// Shared daylight palette for the sky, fog, sunlight and water.
const daylight = {
  sunOffset: new V3(29, 30, -14),
  sunColor: 0xfff1c4,
  fogColor: 0xb3dce2,
  skyTop: new THREE.Color(0x167ac0),
  skyHorizon: new THREE.Color(0xfff3c7),
  skyGlow: new THREE.Color(0xffedbf),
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
  vec3 color = mix(skyHorizon, skyTop, 1.0 - exp(-height * 4.2));
  return mix(color, skyGlow, pow(towardSun, 11.0) * 0.58);
}
`;
