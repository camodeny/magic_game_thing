// A high blue dome with a warm band of haze at the horizon.
{
  const material = new THREE.ShaderMaterial({
    uniforms: daylightUniforms,
    side: THREE.BackSide,
    depthWrite: false,
    vertexShader: `
      varying vec3 skyRay;
      void main() {
        skyRay = position;
        gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
      }`,
    fragmentShader: `
      varying vec3 skyRay;
      ${daylightGLSL}
      void main() {
        vec3 direction = normalize(skyRay);
        float r = distance(direction,sunDirection);
        vec3 sky = daylightSky(direction) + vec3(1.,.83,.5) * exp(-r * 13.);
        gl_FragColor = vec4(mix(sky,vec3(1.,1.,.96),1.-smoothstep(.034,.037,r)),1.);
        #include <tonemapping_fragment>
        #include <encodings_fragment>
      }`,
  });
  const sky = new THREE.Mesh(new THREE.SphereGeometry(600, 48, 24), material);
  sky.renderOrder = -1;
  scene.add(sky);
}
// Paint clouds once in overlapping strokes. Larger lobes cast cool shadows on
// the flat base, with a broken sunlit edge along each crest.
function cloudTexture(seed) {
  const canvas = document.createElement("canvas");
  canvas.width = 1024;
  canvas.height = 512;
  const g = canvas.getContext("2d");
  const random = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
  function stroke(x, y, w, h, color) {
    g.fillStyle = color;
    g.beginPath();
    g.ellipse(x, y, w, h, 0, 0, Math.PI * 2);
    g.fill();
  }
  const puffs = [];
  for (let i = 0; i < 50; i++) {
    const x = 90 + random() * 844,
      strength = Math.sin(((x - 70) / 880) * Math.PI);
    const r = (20 + random() * 85) * strength + 12;
    const y = 393 - (0.3 + random() * 0.7) * strength * (155 + 80 * Math.cos(x * 0.013 + (seed % 3)));
    puffs.push([x, Math.min(392 - r * 0.25, y), r]);
    stroke(x, 385, r * 1.55, 30, "#afd7df");
  }
  puffs.sort((a, b) => a[1] - b[1]);
  for (const [x, y, r] of puffs) {
    stroke(x, (y + 384) / 2, r, Math.max(12, (395 - y) / 2), "#b1d6e3");
    for (let k = 0; k < 32; k++) {
      const a = random() * 6.28,
        d = random() * 0.84;
      const u = x + r * Math.cos(a) * d,
        v = y + r * Math.sin(a) * d * 0.76;
      const size = r * (0.13 + random() * 0.38);
      stroke(u, v, size * 1.3, size, "#fffef1");
      stroke(u - size * 0.18, v + size * 0.38, size * 1.24, size * 0.88, v > 310 ? "#cee6e9" : "#ebf6ef");
    }
    stroke(x, y + r * 0.32, r * 0.93, r * 0.72, y > 312 ? "#c1dfea" : "#e0f0f1");
  }
  for (let i = 0; i < 100; i++) {
    const x = 60 + random() * 904;
    stroke(x, 375 + random() * 58, random() * Math.min(x, 1024 - x, 165), random() * 9, "#bddfea");
  }
  for (let i = 0; i < 70; i++)
    stroke(85 + random() * 854, 415 + random() * 69, random() * 81, random() * 3, "#fffef3aa");
  return new THREE.CanvasTexture(canvas);
}
const cloudRig = new THREE.Group();
scene.add(cloudRig);
{
  const maps = [173, 893, 951, 674].map(cloudTexture);
  const geo = new THREE.PlaneGeometry(1, 1);
  for (let i = 0; i < 22; i++) {
    const a = i * 2.39996,
      r = 405 + (i % 3) * 18;
    const mat = basic(0xffffff, {
      map: maps[i % 4],
      transparent: true,
      opacity: i % 3 === 0 ? 0.94 : 0.78,
      depthWrite: false,
      fog: false,
    });
    const cloud = new THREE.Mesh(geo, mat);
    cloud.position.set(Math.sin(a) * r, 85 + ((i * 73) % 175), -Math.cos(a) * r);
    cloud.lookAt(0, 0, 0);
    cloud.scale.set(185 + ((i * 53) % 176), 58 + ((i * 79) % 127), 1);
    cloudRig.add(cloud);
  }
}
