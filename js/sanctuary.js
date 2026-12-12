// The high sanctuary. Bake the cliff, ruined colonnade and trees into one
// vertex-coloured mesh so each eye only needs one draw for the masonry.
const fallsTime = { value: 0 };
{
  const points = [],
    colors = [];
  const transform = new THREE.Object3D(),
    p = new V3(),
    c = new THREE.Color();
  function piece(geo, tint, x, y, z, w, h, d, roll = 0, yaw = 0) {
    transform.position.set(x, y, z);
    transform.rotation.set(0, yaw, roll);
    transform.scale.set(w, h, d);
    transform.updateMatrix();
    c.set(tint);
    for (let i = 0; i < (geo.index || geo.attributes.position).count; i++) {
      p.fromBufferAttribute(geo.attributes.position, geo.index ? geo.index.getX(i) : i).applyMatrix4(
        transform.matrix,
      );
      points.push(p.x, p.y, p.z);
      colors.push(c.r, c.g, c.b);
    }
  }
  const column = new THREE.CylinderGeometry(1, 0.83, 1, 7),
    rock = new THREE.IcosahedronGeometry(1, 0),
    crag = new THREE.CylinderGeometry(1, 0.28, 1, 6),
    cube = new THREE.BoxGeometry(),
    rim = new THREE.TorusGeometry(1, 0.067, 6, 44, 4.95);
  const stone = 0x9e967a,
    ivory = 0xefe3ba;
  function island(x, y, z, s, seed) {
    const noise = (i) => hash2(i, seed);
    piece(rock, 0x42545b, x, y - 6 * s, z, 13 * s, 10 * s, 10 * s);
    // Layered, tapered rock spurs and hanging vines under the canopy.
    for (let j = 0; j < 80; j++) {
      const a = j * 2.4,
        r = (6 + noise(j + 380) * 5) * s;
      const u = x + r * Math.cos(a),
        v = z + 0.78 * r * Math.sin(a);
      const len = (4 + noise(j + 410) * 8) * s;
      piece(
        rock,
        j % 2 ? 0x596562 : 0x374e57,
        u,
        y - len * 0.52,
        v,
        1.45 * s,
        len * 0.67,
        1.4 * s,
        0.14 * Math.cos(a),
      );
      const drop = (1.2 + noise(j + 500) * 5) * s;
      piece(
        column,
        j % 3 ? 0x577d38 : 0x90a638,
        x + Math.cos(a) * 11.4 * s,
        y - drop * 0.38,
        z + Math.sin(a) * 8.6 * s,
        0.17 * s,
        drop,
        0.19 * s,
        0.05,
      );
    }
    for (let i = 0; i < 39; i++) {
      const a = i * 2.4,
        r = (4 + noise(i) * 7) * s,
        u = x + Math.cos(a) * r,
        v = z + Math.sin(a) * r * 0.74,
        h = s * (3 + noise(i + 42) * 9) + (12 * s - r) * 0.72,
        top = y + s * (noise(i + 90) * 2 - 1.6),
        w = s * (1.5 + noise(i + 155) * 2.4);
      piece(
        crag,
        [0x696b64, 0x546465, 0x798275, 0x626763][i % 4],
        u,
        top - h / 2,
        v,
        w,
        h,
        w,
        0.18 * Math.cos(a),
        a,
      );
      piece(rock, i % 2 ? 0x8bac46 : 0x769d38, u, top, v, w * 1.15, s * 1.45, w * 1.15);
      if (i % 4 === 0) piece(rock, 0x44565c, u, top - h - s * 1.8, v, w * 0.28, s * 1.2, w * 0.3, a);
    }
    for (let i = 0; i < 13; i++) {
      const u = x + (noise(i + 14) - 0.5) * 21 * s,
        v = z + (noise(i + 243) - 0.5) * 8 * s;
      piece(column, 0x4b4837, u, y + 1.6 * s, v, 0.32 * s, 4 * s, 0.32 * s);
      for (let j = 0; j < 6; j++) {
        piece(
          rock,
          [0x3c783d, 0x689331, 0xa8bc3a][j % 3],
          u + Math.sin(j * 4) * s * 1.5,
          y + (3 + j * 0.37) * s,
          v + Math.cos(j * 4) * s * 1.5,
          s * 2.3,
          s * 1.55,
          s * 2.1,
          j,
        );
      }
    }
  }
  island(27, 20, -99, 1, 14);
  island(71, 30, -129, 0.44, 28);
  island(-51, 27, -132, 0.65, 25);
  // A tilted, fractured arc with a hanging crystal and gilded stone joints.
  piece(rim, ivory, 27, 33, -103, 11, 11, 11, -0.91, -0.22);
  for (let i = 0; i < 15; i++) {
    const a = -0.91 + i * 0.35;
    piece(
      cube,
      i % 3 ? stone : 0xedb651,
      27 + Math.cos(a) * 10.8,
      33 + Math.sin(a) * 11,
      -103 + Math.cos(a) * 2.4,
      2.25,
      0.65,
      2.2,
      a,
    );
  }
  for (let i = 0; i < 9; i++) {
    const a = 4.28 + i * 0.113;
    piece(rock, stone, 27 + 11 * Math.cos(a), 33 + 11 * Math.sin(a), -103, 0.44, 0.7, 0.4, a);
  }
  piece(new THREE.OctahedronGeometry(), 0x35ead8, 27, 33, -103, 1.85, 4.1, 1.85);
  for (const side of [-1, 1]) {
    for (let i = 0; i < 4; i++) {
      const x = 27 + side * (5 + i * 1.75),
        h = [8, 14, 10, 6][i],
        z = -94 - i;
      piece(column, stone, x, 20 + h / 2, z, 0.72, h, 0.72);
      for (const yy of [22, 19 + h, 20 + h]) piece(cube, ivory, x, yy, z, 1.85, 0.62, 1.85);
      piece(cube, 0xb33b26, x, 17 + h, z + 1, 0.92, 5, 0.08);
    }
  }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(points, 3));
  g.setAttribute("color", new THREE.Float32BufferAttribute(colors, 3));
  g.computeVertexNormals();
  const mat = toon(0xffffff, 0.08);
  mat.vertexColors = true;
  scene.add(new THREE.Mesh(g, mat));
  // Thin ribbons of water break into mist above the lake.
  const falls = new THREE.Mesh(
    new THREE.PlaneGeometry(3.5, 21),
    new THREE.ShaderMaterial({
      uniforms: { time: fallsTime },
      transparent: true,
      depthWrite: false,
      side: THREE.DoubleSide,
      vertexShader: `varying vec2 v;
      void main(){v=uv;gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);}`,
      fragmentShader: `varying vec2 v;uniform float time;
      void main(){
        float edge=abs(v.x-.5);
        float strand=sin(v.x*55.+v.y*3.)*.5+.5;
        float spray=sin(v.y*25.+time*6.+v.x*34.);
        float alpha=(1.-smoothstep(.26,.47,edge+strand*.09))*smoothstep(.04,.69,v.y+.1*spray);
        gl_FragColor=vec4(mix(vec3(.36,.86,.92),vec3(.96,1.,1.),strand*.67+spray*.17),alpha*.9);
      }`,
    }),
  );
  falls.position.set(25, 10.3, -89);
  scene.add(falls);
}

// One small flock circles the valley. Each pair of wings shares a keel.
const flockCount = 11,
  wings = new THREE.BufferGeometry();
wings.setAttribute("position", new THREE.BufferAttribute(new Float32Array(flockCount * 18), 3));
const flock = new THREE.Mesh(wings, basic(0x234451, { side: THREE.DoubleSide }));
flock.frustumCulled = false;
scene.add(flock);
function updateSanctuary(t) {
  fallsTime.value = t;
  const v = wings.attributes.position;
  for (let i = 0; i < flockCount; i++) {
    const a = t * 0.076 + i * 0.053 + Math.sin(i * 49) * 0.17;
    const x = Math.sin(a) * 39 - 10,
      y = 19 + Math.sin(i * 49) * 3 + Math.cos(t * 0.38 + i),
      z = -69 + Math.cos(a) * 17 + i * 0.8;
    const tip = 0.29 + 0.34 * Math.sin(t * 5 + i) * Math.max(0, Math.sin(a * 12 + i));
    for (let j = 0; j < 2; j++) {
      const n = i * 6 + j * 3,
        d = (j ? 1 : -1) * 0.76;
      v.setXYZ(n, x - 0.07, y, z + 0.23);
      v.setXYZ(n + 1, x + 0.07, y + 0.01, z - 0.22);
      v.setXYZ(n + 2, x + d, y + tip, z + d * 0.4);
    }
  }
  v.needsUpdate = true;
}

// Wind pennants flank the targets. Their free ends move with the grass.
{
  const cloth = document.createElement("canvas");
  cloth.width = 128;
  cloth.height = 512;
  const g = cloth.getContext("2d");
  g.fillStyle = "#c33a23";
  g.beginPath();
  g.moveTo(0, 0);
  g.lineTo(128, 0);
  g.lineTo(128, 512);
  g.lineTo(64, 432);
  g.lineTo(0, 512);
  g.fill();
  g.strokeStyle = "#ffd78d";
  g.lineWidth = 5;
  g.beginPath();
  g.moveTo(9, 0);
  g.lineTo(9, 482);
  g.lineTo(64, 410);
  g.lineTo(119, 482);
  g.lineTo(119, 0);
  g.stroke();
  g.translate(64, 166);
  for (const angle of [-0.42, 0.42]) {
    g.beginPath();
    g.ellipse(0, 0, 22, 82, angle, 0, Math.PI * 2);
    g.stroke();
  }
  g.fillStyle = "#fff5cb";
  g.beginPath();
  g.moveTo(0, -39);
  g.lineTo(10, 0);
  g.lineTo(0, 39);
  g.lineTo(-10, 0);
  g.fill();
  const banner = new THREE.MeshBasicMaterial({
    map: new THREE.CanvasTexture(cloth),
    side: THREE.DoubleSide,
    alphaTest: 0.48,
  });
  banner.onBeforeCompile = (sh) => {
    sh.uniforms.windTime = grassTime;
    sh.vertexShader =
      "uniform float windTime;\n" +
      sh.vertexShader.replace(
        "#include <begin_vertex>",
        `
      vec3 transformed=position;
      float freeEnd=1.-uv.y;
      float phase=windTime*3.-freeEnd*7.+uv.x+modelMatrix[3].x;
      transformed.x+=freeEnd*freeEnd*(.41+.19*sin(phase));
      transformed.z+=freeEnd*.25*cos(phase);
      transformed.y+=freeEnd*freeEnd*.14*(1.+sin(phase*.56));
      vColorWave=.88+.12*cos(phase);`,
      );
    sh.vertexShader = "varying float vColorWave;\n" + sh.vertexShader;
    sh.fragmentShader =
      "varying float vColorWave;\n" +
      sh.fragmentShader.replace(
        "#include <map_fragment>",
        "#include <map_fragment>\ndiffuseColor.rgb*=vColorWave;",
      );
  };
  const flagGeo = new THREE.PlaneGeometry(0.7, 2.8, 4, 16);
  for (const side of [-1, 1]) {
    const x = side * 3.65;
    const flag = new THREE.Mesh(flagGeo, banner);
    flag.position.set(x, 2.62, -10);
    const post = new THREE.Mesh(new THREE.CylinderGeometry(0.042, 0.073, 4.29, 7), toon(0x63452d));
    post.position.set(x, 2.14, -10.1);
    const beam = new THREE.Mesh(new THREE.CylinderGeometry(0.04, 0.04, 1.02, 8), toon(0x966533));
    beam.rotation.z = Math.PI / 2;
    beam.position.set(x, 4.02, -10);
    const finial = new THREE.Mesh(new THREE.OctahedronGeometry(0.12), toon(0xffbf53));
    finial.scale.y = 1.85;
    finial.position.set(x, 4.3, -10.1);
    scene.add(flag, post, beam, finial);
  }
}
