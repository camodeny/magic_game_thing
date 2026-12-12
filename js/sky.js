// Sky dome, sun disc and drifting cloud banks.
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
        float alignment = dot(direction, sunDirection);
        float radius = sqrt(max(0., 2. - 2. * alignment));
        float aa = max(fwidth(radius), .0001);
        float disc = 1. - smoothstep(.061 - aa, .061 + aa, radius);
        float orbit = min(abs(radius - .094), abs(radius - .105));
        vec3 sky = daylightSky(direction);
        sky += vec3(.49,.24,.09) * exp(-radius * 14.);
        sky += vec3(.55,.41,.24) * (1. - smoothstep(.0004,.0004 + aa,orbit));
        gl_FragColor = vec4(mix(sky, vec3(1.,.96,.78), disc), 1.);
        #include <tonemapping_fragment>
        #include <encodings_fragment>
      }`,
  });
  const sky = new THREE.Mesh(new THREE.SphereGeometry(600, 48, 24), material);
  sky.renderOrder = -1;
  scene.add(sky);
}
// A single points draw for the stars, above the mountain line.
{
  const stars = [],
    direction = new V3();
  for (let i = 0; i < 2200; i++) {
    const azimuth = rand(0, 2 * Math.PI),
      y = rand(0.23, 1),
      r = Math.sqrt(1 - y * y);
    direction.set(r * Math.cos(azimuth), y, r * Math.sin(azimuth));
    if (direction.dot(daylightUniforms.sunDirection.value) > 0.992) continue;
    stars.push(520 * direction.x, 520 * y, 520 * direction.z);
  }
  const skyPoints = new THREE.BufferGeometry();
  skyPoints.setAttribute("position", new THREE.Float32BufferAttribute(stars, 3));
  scene.add(
    new THREE.Points(
      skyPoints,
      new THREE.PointsMaterial({
        size: 2.8,
        map: dotTex,
        fog: false,
        transparent: true,
        opacity: 0.8,
        depthWrite: false,
        blending: THREE.AdditiveBlending,
      }),
    ),
  );
}
const cloudRig = new THREE.Group();
scene.add(cloudRig);
{
  // Soft layered cloud banks painted into a shared translucent texture.
  const canvas = document.createElement("canvas");
  canvas.width = 512;
  canvas.height = 256;
  const ctx = canvas.getContext("2d");
  for (let i = 0; i < 180; i++) {
    const x = 256 + (Math.random() - 0.5) * 390,
      y = 135 + (Math.random() - 0.5) * 70;
    const taper = Math.max(0, 1 - Math.abs(x - 256) / 220),
      radius = rand(15, 45) * taper;
    if (radius < 1) continue;
    const grad = ctx.createRadialGradient(x, y, 0, x, y, radius);
    grad.addColorStop(0, "rgba(255,255,255,0.09)");
    grad.addColorStop(1, "rgba(255,255,255,0)");
    ctx.fillStyle = grad;
    ctx.beginPath();
    ctx.ellipse(x, y, radius * 1.7, radius * 0.65, 0, 0, Math.PI * 2);
    ctx.fill();
  }
  const tex = new THREE.CanvasTexture(canvas),
    mat = new THREE.MeshBasicMaterial({
      map: tex,
      transparent: true,
      color: 0xffb9be,
      opacity: 0.4,
      depthWrite: false,
      fog: false,
      side: THREE.DoubleSide,
    }),
    geo = new THREE.PlaneGeometry(1, 1);
  for (let i = 0; i < 18; i++) {
    const a = (i / 18) * Math.PI * 2 + rand(-0.12, 0.12),
      r = rand(300, 470),
      cloud = new THREE.Mesh(geo, mat);
    cloud.position.set(Math.cos(a) * r, rand(95, 180), Math.sin(a) * r);
    cloud.rotation.y = -Math.PI / 2 - a;
    cloud.scale.set(rand(120, 230), rand(55, 85), 1);
    cloudRig.add(cloud);
  }
}
