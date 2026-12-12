// A closed spline runs through the spell centres. Its parameter is measured in
// slots so the light leaving one spell enters its neighbour on the same beat.
const currentMath = `
 const float TAU=6.2831853;
 float beat(float phase){return pow(.5+.5*cos(TAU*phase),6.);}
 float current(float u,float t,float strand){
    float nearSpell=.5+.5*cos(TAU*u);
    float spread=.005+.009*nearSpell;
    return spread*(.6*sin(TAU*u-t*2.4+strand)+.37*sin(2.*TAU*u-t*3.8+strand*2.));
 }
 float pulseAt(float u,float t){return beat(u*.5-t*.57);}
`;
// Captions only appear as the hand approaches a spell.
const orbCaption = new THREE.PlaneGeometry(SLOT_SIZE * 1.48, SLOT_SIZE * 0.36);
const orbHalo = new THREE.PlaneGeometry(SLOT_SIZE * 1.66, SLOT_SIZE * 1.66);
const orbNames = new Map();
const overlay = { transparent: true, depthWrite: false, depthTest: false, fog: false };
function orbName(label) {
  if (orbNames.has(label)) return orbNames.get(label);
  const c = document.createElement("canvas");
  c.width = 512;
  c.height = 128;
  const g = c.getContext("2d");
  g.textAlign = "center";
  g.textBaseline = "middle";
  g.font = "italic 72px Georgia,serif";
  g.shadowColor = "#160a2f";
  g.shadowBlur = 19;
  g.strokeStyle = "#1d112f";
  g.lineWidth = 7;
  g.lineJoin = "round";
  g.strokeText(label, 256, 66, 458);
  g.fillStyle = "#fff8dd";
  g.fillText(label, 256, 66, 458);
  const tex = new THREE.CanvasTexture(c);
  orbNames.set(label, tex);
  return tex;
}
// Luminous grains trace each spell in three dimensions. The first stream is
// dense enough to read at rest. A second, sparser stream sheds free sparks.
const dustGeometry = (() => {
  const g = new THREE.BufferGeometry(),
    seed = [];
  // Negative seed distinguishes evenly sampled strands from loose particles.
  for (let j = 0; j < 2; j++) for (let i = 0; i < 300; i++) seed.push(i / 300, j ? 0.77 : 0.26, -0.4);
  for (let i = 0; i < (LOWEND ? 490 : 760); i++) seed.push(Math.random(), Math.random(), Math.random());
  g.setAttribute("position", new THREE.Float32BufferAttribute(seed, 3));
  return g;
})();
const streamVertex = `
 uniform float time,focus,seed,disc;
 ${currentMath}
 uniform int form,variant;
 uniform float phase;
 uniform vec3 tangent;
 attribute vec3 destination;
 varying float light,hot;
 const float tau=6.283185;
 void main(){
  float t=time+seed;
  float k=position.x,h=position.y,j=position.z;
  bool thread=j<0.;
  if(thread){
    j=.5;
    if(form==2)h=(floor(k*15.)+.5)/15.;
    if(form==3&&h<.5)j=.24;
    if(form==5)h=(floor(k*11.)+.5)/11.;
  }
  float a=tau*k,side=h>.5?1.:-1.;
  float p=fract(k+t*.37);
  vec3 v;
  light=.48+j*.52;
  hot=pow(j,4.);
  if(form==0){
    // The ascending spiral widens and breaks into embers at its crest.
    a=p*15.-t*4.+side*1.56;
    float r=(.13+.6*sin(p*3.14))*(.7+.37*j);
    v=vec3(r*cos(a),p*1.86-.89+.12*sin(3.*a),r*sin(a));
    v.x+=.2*sin(7.*p-t*2.);
    hot+=.54*(1.-p);
  }else if(form==1){
    // Twin currents braided into a slowly turning knot.
    a+=t*.9;
    float b=2.*a+t*.41;
    float r=.55+.27*cos(3.*a);
    v=vec3(r*cos(b),r*sin(b),.48*sin(3.*a));
    light*=.74+.25*cos(5.*a-t*6.);
  }else if(form==2){
    // Faceted crystal spires, traced along their edges from foot to tip.
    float stem=floor(k*3.)-1.;
    p=fract(k*3.+t*.26);
    a=floor(h*5.)*tau/5.+t*.72;
    float r=(.27-.073*abs(stem))*min(1.,min(p*4.,(1.-p)*3.));
    v=vec3(stem*(.32+.21*p)+cos(a)*r,p*(1.68-.46*abs(stem))-.74,sin(a)*r);
    hot+=p*.42;
  }else if(form==3){
    // Reveal blinks, with a second ring of moving dust in the iris.
    float blink=1.-.92*pow(max(0.,cos(t*1.62)),72.);
    v=vec3(.98*cos(a),.51*sin(a)*(.5+.5*abs(sin(a)))*blink,.12*cos(a));
    if(j<.4){
      float r=.14+.17*fract(j*2.5+t*.31);
      v=vec3(.13*sin(t)+r*cos(a),r*sin(a)*blink,.24);
      light=.83;hot=.44;
    }
    if(j>.89)v.xy*=1.18+.18*sin(t+a*9.);
  }else if(form==4){
    // A butterfly unfurls as its wings beat towards the viewer.
    float beat=.44+.41*sin(t*4.9);
    float s=sin(a),c=cos(a);
    float x=.06+(.49+.21*s)*(1.+c);
    v=vec3(side*x*cos(beat),s*.71+.12*sin(t*3.),x*sin(beat));
    if(j<.17)v=vec3(side*k*.27,k*.6+.22,.1);
    else v.xz*=.70+.18*sin(3.*a);
  }else if(form==5){
    // Separate seams fly apart and reassemble.
    float ray=floor(11.*h);
    if(thread)k=fract(k*11.);
    a=ray*2.4+t*.38;
    float r=(.08+.82*k)*(.73+.32*sin(3.*t+ray));
    a+=.17*sin(floor(k*5.)*2.+ray);
    v=vec3(cos(a)*r,sin(a)*r,r*.46*sin(ray));
    hot+=.65*(1.-k);
  }else{
    a+=t*.61;
    v=vec3(.5*cos(a),.5*sin(a),.33*sin(2.*a));
    light*=.46;
  }
  // Form spells have their own silhouettes and motion within each colour family.
  if(variant==1 || variant==2 || variant==3){
    float axis=floor(k*3.);
    float edge=fract(k*3.+t*.22)*2.-1.;
    float corner=mod(floor(k*12.),2.)*2.-1.;
    v=axis<1.?vec3(edge,side,corner):(axis<2.?vec3(side,edge,corner):vec3(corner,side,edge));
    v*=variant==1?vec3(.83,.62,.14):(variant==2?vec3(.82,.14,.62):vec3(.52));
    float angle=.48+.32*sin(t);
    v.xz=mat2(cos(angle),sin(angle),-sin(angle),cos(angle))*v.xz;
    v.y+=v.z*.31;
  }else if(variant==4){
    float r=.27+.11*cos(p*12.-t);
    v=vec3(r*cos(a*6.),1.7*k-.85,r*sin(a*6.));
  }else if(variant==5){
    v=vec3(cos(a),.47*sin(a),sin(a))*(.18+.75*fract(t*.54+floor(h*3.)/3.));
  }else if(variant==6){
    a+=t;
    v=vec3(cos(a),sin(a)*cos(3.*a),sin(a)*sin(3.*a))*.72;
  }else if(variant==7){
    float r=.92*(1.-p);
    v=vec3(r*cos(16.*p+t),r*sin(16.*p+t),p-.5);
  }else if(variant==8){
    v=vec3(cos(a),.22*sin(a)+side*.32,sin(a))*.73;
    v.y+=.22*sin(t*2.);
  }
  if(!thread)v+=vec3(sin(h*633.),cos(j*170.),sin(k*777.))*(.024+.053*j);
  if(!thread&&h<.175){
    v*=1.+p*.47;
    v.y+=p*.38;
    light*=1.-p;
  }
  v.y+=.045*sin(t*2.);
  // Loose sparks peel off the filament, join the spell, then rejoin the
  // outgoing current. The bright pulse follows the same phase on both.
  float surge=pulseAt(phase,time);
  if(!thread && h<.44){
    float f=fract(k+time*.94);
    float u=phase+(f-.5)*.74;
    float bend=current(u,time,floor(j*3.)*2.1)/.035;
    vec3 sideway=normalize(cross(tangent,vec3(0.,0.,1.)));
    vec3 trail=tangent*((f-.5)*2.45)+sideway*(bend+(j-.5)*.17);
    float blend=smoothstep(.0,.36,min(f,1.-f));
    v=mix(trail,v,blend);
    light*=.75+surge*.4;
  }
  v*=1.+.08*surge;
  light*=.94+.25*surge;
  // Unbound threads flutter and drift. Keep part of each silhouette in
  // the current so a player can still recognise the resting spells.
  float drift=time*.92+seed*5.;
  float loose=(1.-focus)*(.59+.24*sin(drift));
  float lane=thread?side:floor(h*4.)-1.5;
  float bend=sin(k*tau*2.+drift*2.+lane);
  vec3 wisp=vec3((k-.5)*1.85,.34*bend+.25*lane,.45*cos(k*tau+drift+lane));
  wisp.xy=mat2(cos(drift),sin(drift),-sin(drift),cos(drift))*wisp.xy;
  v=mix(v,wisp,loose*(thread?.48:.79));
  v+=loose*vec3(.34*sin(drift),.33*cos(drift*1.3),.36*sin(drift*.88));
  float gather=smoothstep(.03+.19*position.x,.9+.1*position.x,focus);
  v=mix(v,destination,gather);
  vec4 mv=modelViewMatrix*vec4(v*.035,1.);
  gl_Position=projectionMatrix*mv;
  gl_PointSize=clamp((thread?3.4:1.5+hot*2.6+focus)*disc*projectionMatrix[1][1]*.36/-mv.z,1.15,14.);
  if(thread){light=.24+.065*surge;hot=.09;}
  light*=1.-.72*gather;
 }`;
const streamFragment = `
 uniform vec3 tint;uniform float visibility;
 varying float light,hot;
 void main(){
   vec2 p=gl_PointCoord*2.-1.;
   float fade=max(0.,1.-dot(p,p));
   gl_FragColor=vec4(mix(tint,vec3(1.),min(1.,hot*.76)),visibility*fade*fade*light);
 }`;
const families = [
  ["Force", "Push", "Pull", "Lift", "Slam", "Yank", "Fall"],
  ["Bind", "Chain", "Hold", "Float", "Grapple", "Well", "Ring"],
  ["Shape", "Pillar", "Wall", "Spikes", "Steps", "Tower", "Cage"],
  ["Reveal", "Glyphs", "Pulse", "Seek", "Dispel"],
  ["Create", "Crate", "Platform", "Orb"],
  ["Break", "Shatter", "Unmake", "Rain", "Volley", "Fault", "Burst"],
];
const spectra = [0xff5314, 0x159fff, 0xb769ff, 0xffba17, 0x15ff9b, 0xff1655, 0x916aff];
function spellOrb(data, dir, disc) {
  const root = new THREE.Group();
  root.position.copy(dir).multiplyScalar(SLOT_R);
  root.userData.dir = dir.normalize();
  let form = families.findIndex((group) => group.includes(data.label));
  if (form < 0) form = 6;
  const tint = new THREE.Color(spectra[form]);
  // Direction of travel distinguishes rising, falling and lateral forms.
  const angle = { Push: -1.57, Pull: 1.57, Lift: 0, Slam: Math.PI, Yank: 1.57, Fall: Math.PI };
  const variants = {
    Wall: 1,
    Platform: 2,
    Crate: 3,
    Pillar: 4,
    Tower: 4,
    Pulse: 5,
    Ring: 5,
    Orb: 6,
    Unmake: 7,
    Well: 7,
    Float: 8,
  };
  const phase = { value: 0 };
  const tangent = new V3(dir.y, -dir.x, 0).normalize();
  root.userData.flow = { phase, tangent, connected: false };
  const uniforms = {
    phase,
    tangent: { value: tangent },
    variant: { value: variants[data.label] || 0 },
    tint: { value: tint },
    time: gardenTime,
    visibility: { value: 0 },
    focus: { value: 0 },
    form: { value: form },
    disc: { value: disc },
    seed: { value: dir.x + 2 * dir.y },
  };
  const relic = spellRelic(data.label, form, uniforms.variant.value);
  const solid = new THREE.Mesh(
    relic.shell,
    new THREE.ShaderMaterial({
      ...overlay,
      uniforms,
      vertexShader: relicVertex,
      fragmentShader: relicFragment,
    }),
  );
  solid.renderOrder = 1000;
  root.add(solid);
  const stream = new THREE.Points(
    relic.dust,
    new THREE.ShaderMaterial({
      ...overlay,
      uniforms,
      blending: THREE.AdditiveBlending,
      vertexShader: streamVertex,
      fragmentShader: streamFragment,
    }),
  );
  stream.rotation.z = angle[data.label] || 0;
  stream.frustumCulled = false;
  stream.renderOrder = 1001;
  root.add(stream);
  const halo = new THREE.Mesh(
    orbHalo,
    basic(tint, { ...overlay, map: dotTex, blending: THREE.AdditiveBlending }),
  );
  halo.renderOrder = 1000;
  root.add(halo);
  const caption = new THREE.Mesh(
    orbCaption,
    basic(0xffffff, { ...overlay, map: orbName(data.label || "?") }),
  );
  caption.position.y = -0.044;
  caption.renderOrder = 1002;
  root.add(caption);
  let target = 0,
    lastTime = clockT;
  root.userData.animate = (t, vis, focus) => {
    const dt = Math.min(0.06, t - lastTime);
    lastTime = t;
    target = THREE.MathUtils.clamp(target + ((focus ? 1 : -1) * dt) / 0.29, 0, 1);
    const turn = 0.29 * Math.sin(t * 1.8 + dir.y);
    stream.rotation.y = turn * target;
    solid.rotation.copy(stream.rotation);
    solid.visible = target > 0.49;
    const opacity = vis * (data.off ? 0.17 : 1);
    root.visible = opacity > 0.001;
    uniforms.visibility.value = opacity;
    uniforms.focus.value = target;
    root.scale.setScalar(disc * (1 + target * 0.32));
    halo.material.opacity = opacity * (0.52 + 0.1 * Math.sin(t * 3 + form) + target * 0.22);
    caption.visible = target > 0.04;
    caption.material.opacity = opacity * target;
  };
  root.userData.tint = tint;
  return root;
}
function connectOrbs(slots, two) {
  const positions = [],
    sides = [],
    tints = [],
    coords = [],
    indices = [],
    links = [];
  const paths = two
    ? [
        [0, 1, 2, 3, 4, 5],
        [0, 6, 7, 3, 8, 9],
      ]
    : [[0, 1, 2, 3, 4, 5]];
  const steps = 40;
  for (const path of paths) {
    const ids = path.filter((i) => slots[i]);
    if (ids.length < 2) continue;
    const centers = ids.map((i) => slots[i].position);
    const loop = new THREE.CatmullRomCurve3(centers, true, "catmullrom", 0.56);
    const count = ids.length;
    const eye = new V3(0, 0, 1);
    const cycles = Math.max(1, Math.round(count / 2)) * 2;
    for (let k = 0; k < count; k++) {
      const i = ids[k],
        j = ids[(k + 1) % count],
        a = slots[i],
        b = slots[j],
        start = positions.length / 3;
      const phase = (k * cycles) / count;
      // Shared top and bottom slots inherit the phase of the first ring.
      if (!a.userData.flow.connected) {
        a.userData.flow.phase.value = phase;
        const tangent =
          count === 2 ? new V3().subVectors(b.position, a.position).normalize() : loop.getTangent(k / count);
        a.userData.flow.tangent.copy(tangent);
        a.userData.flow.connected = true;
      }
      links.push([i, j, start]);
      for (let step = 0; step <= steps; step++) {
        const t = step / steps,
          u = (k + t) / count;
        let p, side;
        if (count === 2) {
          // A pair of spells gets two curved return paths instead of doubling back.
          side = new V3().subVectors(b.position, a.position).cross(eye).normalize();
          p = a.position
            .clone()
            .lerp(b.position, t)
            .addScaledVector(side, 0.025 * Math.sin(t * Math.PI));
        } else {
          p = loop.getPoint(u);
          side = loop.getTangent(u).cross(eye).normalize();
        }
        const color = a.userData.tint.clone().lerp(b.userData.tint, t * t * (3 - 2 * t));
        for (const d of [-1, 1]) {
          positions.push(p.x, p.y, p.z);
          sides.push(side.x, side.y, side.z);
          coords.push(u * cycles, d);
          tints.push(color.r, color.g, color.b);
        }
        const s = start + step * 2;
        if (step) indices.push(s - 2, s - 1, s, s, s - 1, s + 1);
      }
    }
  }
  const geo = new THREE.BufferGeometry();
  geo.setAttribute("position", new THREE.Float32BufferAttribute(positions, 3));
  geo.setAttribute("across", new THREE.Float32BufferAttribute(sides, 3));
  geo.setAttribute("uv", new THREE.Float32BufferAttribute(coords, 2));
  geo.setAttribute("tint", new THREE.Float32BufferAttribute(tints, 3));
  geo.setIndex(indices);
  const active = new THREE.BufferAttribute(new Float32Array(positions.length / 3), 1);
  geo.setAttribute("activeLink", active);
  const mat = new THREE.ShaderMaterial({
    ...overlay,
    side: THREE.DoubleSide,
    blending: THREE.AdditiveBlending,
    uniforms: { time: gardenTime, opacity: { value: 0 } },
    vertexShader: `attribute vec3 tint,across;attribute float activeLink;
   varying vec3 hue;varying vec2 q;varying float charge;
   void main(){
     q=uv;hue=tint;charge=activeLink;
     gl_Position=projectionMatrix*modelViewMatrix*vec4(position+across*(.032*uv.y),1.);
   }`,
    fragmentShader: `uniform float time,opacity;varying vec3 hue;varying vec2 q;varying float charge;
   ${currentMath}
   float hash(float x){return fract(sin(x*48.7)*1253.11);}
   float noise1(float x){
      float a=floor(x);
      return mix(hash(a),hash(a+1.),fract(x))-.5;
   }
   void main(){
     float u=q.x,t=time;
     float pulse=pulseAt(u,t);
     float spread=.5+.5*cos(TAU*u);
     float electric=(noise1(u*23.-t*9.)+.5*noise1(u*41.-t*13.))*.062;
     float y=q.y-current(u,t,0.)/.032;
     float mainArc=abs(y-electric);
     float fork=abs(q.y-current(u,t,2.4)/.032+electric);
     float third=abs(q.y-current(u,t,4.1)/.032);
     float core=exp(-mainArc*45.)+.53*exp(-fork*57.)+.35*exp(-third*62.);
     float mist=exp(-abs(y)*6.)+.66*exp(-fork*8.)+.37*exp(-third*9.);
     float flow=u-t*1.14;
     float glitter=beat(flow*19.)*exp(-abs(y-.22*sin(flow*TAU*11.))*58.);
     float intensity=(.72+.52*charge+.68*pulse)*(1.-.36*spread);
     vec3 color=hue*(.28*mist+core+.4*glitter)+vec3(1.,.92,.85)*(.56*core+.8*glitter);
     gl_FragColor=vec4(color,opacity*intensity);
   }`,
  });
  const mesh = new THREE.Mesh(geo, mat);
  mesh.renderOrder = 999;
  let last = -1;
  mesh.userData.update = (vis, hover) => {
    mat.uniforms.opacity.value = vis;
    if (last === hover) return;
    last = hover;
    for (const [a, b, start] of links) {
      for (let step = 0; step <= steps; step++) {
        const t = step / steps;
        const power = a === hover ? 1 - t : b === hover ? t : 0;
        active.setX(start + step * 2, power);
        active.setX(start + step * 2 + 1, power);
      }
    }
    active.needsUpdate = true;
  };
  return mesh;
}
