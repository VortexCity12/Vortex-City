// Vortex-City backdrop: a twilight neon metropolis skyline beneath a swirling
// purple & amber-gold atmospheric vortex, mirrored across coastal water in one
// fragment shader. Capped frame rate, reduced resolution, and zero GPU usage
// while hidden, minimised, or while the game runs.

const VERT = `attribute vec2 p; void main(){ gl_Position = vec4(p, 0., 1.); }`

const FRAG = `precision highp float;
uniform vec2 uRes; uniform float uT; uniform vec2 uC; uniform float uR;

float hash1(float n){ return fract(sin(n * 127.1) * 43758.5453123); }
float hash2(vec2 p){ return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453123); }
float noise(vec2 x){
  vec2 i = floor(x), f = fract(x);
  f = f * f * (3. - 2. * f);
  return mix(mix(hash2(i), hash2(i + vec2(1., 0.)), f.x),
             mix(hash2(i + vec2(0., 1.)), hash2(i + vec2(1., 1.)), f.x), f.y);
}
float fbm(vec2 p){
  float a = .5, s = 0.;
  for(int i = 0; i < 5; i++){ s += a * noise(p); p = p * 2.04 + vec2(4.7, 3.1); a *= .5; }
  return s;
}

const vec3 VIOLET = vec3(.66, .33, .97);
const vec3 DEEP_VIOLET = vec3(.22, .07, .42);
const vec3 AMBER = vec3(1., .67, .12);
const vec3 EMBER = vec3(1., .42, .10);

// Procedural skyline layer: returns (height above horizon, column seed, local x within tower).
vec3 buildingLayer(float x, float scale, float seed, float maxH){
  float gx = x * scale + seed;
  float col = floor(gx);
  float lx = fract(gx);
  float rnd = hash1(col + seed * 17.3);
  float h = (.18 + .82 * pow(rnd, 1.35)) * maxH;
  // Architectural setbacks & occasional twin spires.
  if(rnd > .76 && abs(lx - .5) > .30) h *= .74;
  if(rnd > .90 && abs(lx - .5) < .055) h += maxH * .22;
  float gap = smoothstep(0., .045, lx) * smoothstep(1., .955, lx);
  return vec3(h * gap, rnd, lx);
}

vec3 skyAndVortex(vec2 uv, vec2 frag){
  float hz = .24;
  float y = max(uv.y - hz, 0.) / (1. - hz);

  // Twilight sky: deep obsidian-violet zenith melting into royal purple & amber horizon glow.
  vec3 sky = mix(vec3(.16, .055, .30), vec3(.025, .010, .055), pow(y, .68));
  sky += mix(EMBER, AMBER, .45) * exp(-y * 5.8) * .52;
  sky += VIOLET * exp(-y * 2.6) * .24;

  // Swirling atmospheric horizon vortex / sunset portal centered above the downtown skyline.
  vec2 vp = (frag - vec2(uC.x, max(uC.y, uRes.y * .48))) / max(uR, 1.);
  vp.y *= 1.28;
  float r = length(vp);
  float ang = atan(vp.y, vp.x);
  float swirl = sin(ang * 3. - log(r + .18) * 5.2 - uT * .38);
  float swirl2 = cos(ang * 2. + r * 3.6 - uT * .24);
  float clouds = fbm(vp * 1.65 + vec2(uT * .025, -uT * .015));
  float ring = exp(-abs(r - .78) * 3.1) * (.55 + .45 * swirl);
  float core = exp(-r * 2.4);
  float ribbons = smoothstep(-.2, .85, swirl * .6 + swirl2 * .4 + clouds * .55) * exp(-r * .85);

  sky += VIOLET * ribbons * .36;
  sky += mix(VIOLET, AMBER, .62) * ring * .58;
  sky += mix(AMBER, vec3(1., .90, .72), .35) * core * .38;

  // Drifting evening cloud strata illuminated from below by the amber sunset.
  float strata = fbm(vec2(uv.x * 3.4 + uT * .014, y * 5.5 - uT * .006));
  sky += mix(EMBER, VIOLET, y) * pow(strata, 2.6) * exp(-y * 2.2) * .42;

  // High twilight stars in the upper sky.
  if(y > .28){
    vec2 sg = frag / 3.4;
    vec2 si = floor(sg);
    float sr = hash2(si);
    if(sr > .987){
      vec2 sc = fract(sg) - .5;
      float tw = .55 + .45 * sin(uT * (1.2 + sr * 4.) + sr * 70.);
      sky += vec3(.95, .86, 1.) * smoothstep(.32, 0., length(sc)) * tw * (y - .28) * 1.3;
    }
  }
  return sky;
}

vec3 renderCity(vec2 uv, vec2 frag, float hz){
  vec3 col = skyAndVortex(uv, frag);
  float above = uv.y - hz;
  float aspect = uRes.x / max(uRes.y, 1.);
  float wx = (uv.x - .5) * aspect;

  // Distant skyline ridge bathed in sunset haze.
  vec3 farB = buildingLayer(wx * .85, 11., 1.7, .17);
  if(above >= 0. && above < farB.x){
    float top = smoothstep(farB.x, farB.x - .012, above);
    vec3 bCol = mix(vec3(.11, .04, .21), DEEP_VIOLET, above / max(farB.x, .001));
    bCol += AMBER * exp(-(farB.x - above) * 55.) * .22;
    col = mix(col, bCol, top * .88);
  }

  // Midground downtown skyscrapers with warm amber & violet lit window grids.
  vec3 midB = buildingLayer(wx, 16.5, 5.3, .27);
  if(above >= 0. && above < midB.x){
    vec3 bCol = mix(vec3(.045, .018, .09), vec3(.085, .032, .16), above / max(midB.x, .001));
    float edge = smoothstep(.14, 0., abs(midB.z - .12));
    bCol += mix(VIOLET, AMBER, .45) * edge * .14;
    vec2 wGrid = vec2(midB.z * 9., above * 165.);
    vec2 wId = floor(wGrid);
    vec2 wUv = fract(wGrid);
    float wMask = step(.22, wUv.x) * step(wUv.x, .78) * step(.26, wUv.y) * step(wUv.y, .76);
    float border = smoothstep(.07, .15, midB.z) * smoothstep(.93, .85, midB.z) * smoothstep(midB.x, midB.x - .012, above);
    float lit = hash2(wId + floor(midB.y * 97.));
    float flick = .82 + .18 * sin(uT * (.7 + lit * 2.5) + lit * 40.);
    if(lit > .56){
      vec3 winCol = lit > .80 ? mix(AMBER, vec3(1., .88, .62), .45) : mix(VIOLET, EMBER, hash1(lit * 31.));
      bCol += winCol * wMask * border * flick * .85;
    }
    if(midB.y > .84 && abs(midB.z - .5) < .06 && abs(above - midB.x) < .004){
      bCol += AMBER * (.55 + .45 * sin(uT * 3.2 + midB.y * 20.)) * 1.4;
    }
    col = bCol;
  }

  // Foreground waterfront silhouette & sweeping causeway traffic light trails.
  vec3 nearB = buildingLayer(wx * 1.12, 23., 11.9, .145);
  if(above >= 0. && above < nearB.x){
    vec3 bCol = vec3(.022, .009, .048);
    vec2 wGrid = vec2(nearB.z * 7., above * 190.);
    vec2 wId = floor(wGrid);
    vec2 wUv = fract(wGrid);
    float wMask = step(.25, wUv.x) * step(wUv.x, .74) * step(.3, wUv.y) * step(wUv.y, .72);
    float lit = hash2(wId + nearB.y * 53.);
    if(lit > .68 && nearB.z > .12 && nearB.z < .88){
      bCol += mix(AMBER, VIOLET, step(.84, lit)) * wMask * .65;
    }
    col = bCol;
  }

  // Shoreline highway light ribbon right at the horizon.
  float hwy = exp(-abs(above - .003) * 260.);
  float streakA = .5 + .5 * sin(wx * 22. - uT * 2.4);
  float streakB = .5 + .5 * sin(wx * 17. + uT * 1.9 + 1.7);
  col += (AMBER * pow(streakA, 4.) + VIOLET * pow(streakB, 3.)) * hwy * .75;
  col += mix(AMBER, VIOLET, .45) * exp(-abs(above) * 75.) * .18;

  return col;
}

void main(){
  vec2 frag = gl_FragCoord.xy;
  vec2 uv = frag / uRes;
  float hz = .24;
  vec3 col;

  if(uv.y >= hz){
    col = renderCity(uv, frag, hz);
  } else {
    // Coastal bay water: distorted mirror reflection of the twilight skyline & vortex.
    float depth = (hz - uv.y) / hz;
    float wave = sin(uv.y * 190. + uT * 2.3 + noise(vec2(uv.x * 9., uv.y * 28. - uT * .6)) * 5.);
    float rippleX = wave * (.003 + depth * .016);
    float mirrorY = hz + (hz - uv.y) * (.82 + .06 * wave);
    vec2 rUv = clamp(vec2(uv.x + rippleX, mirrorY), vec2(0., hz + .001), vec2(1., .995));
    vec3 refl = renderCity(rUv, rUv * uRes, hz);

    vec3 waterBase = mix(vec3(.045, .016, .095), vec3(.012, .005, .028), pow(depth, .75));
    col = mix(refl * vec3(.86, .74, .96), waterBase, .32 + .46 * depth);

    // Specular amber-violet shimmer bands across the water surface.
    float shimmer = pow(max(0., .5 + .5 * wave), 7.) * exp(-depth * 2.4);
    float centerGlow = exp(-abs(uv.x - uC.x / max(uRes.x, 1.)) * 2.8);
    col += mix(VIOLET, AMBER, .65) * shimmer * (.14 + .38 * centerGlow);
  }

  // Soft cinematic vignette & smooth filmic curve.
  float vig = smoothstep(1.22, .28, length((uv - .5) * vec2(1.05, 1.15)));
  col *= .58 + .42 * vig;
  col = col * .92 / (1. + col * .36);
  gl_FragColor = vec4(pow(max(col, 0.), vec3(1.02)), 1.);
}`

export function startOrionPlanet(canvas: HTMLCanvasElement, at = { x: 0.5, y: 0.52, r: 0.34 }): void {
  const gl = canvas.getContext('webgl', { antialias: false, alpha: false, powerPreference: 'low-power' })
  if (!gl) return
  const compile = (type: number, source: string) => {
    const shader = gl.createShader(type)!
    gl.shaderSource(shader, source)
    gl.compileShader(shader)
    return shader
  }
  const program = gl.createProgram()!
  gl.attachShader(program, compile(gl.VERTEX_SHADER, VERT))
  gl.attachShader(program, compile(gl.FRAGMENT_SHADER, FRAG))
  gl.linkProgram(program)
  if (!gl.getProgramParameter(program, gl.LINK_STATUS)) return
  gl.useProgram(program)
  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer())
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW)
  const loc = gl.getAttribLocation(program, 'p')
  gl.enableVertexAttribArray(loc)
  gl.vertexAttribPointer(loc, 2, gl.FLOAT, false, 0, 0)
  const uRes = gl.getUniformLocation(program, 'uRes')
  const uT = gl.getUniformLocation(program, 'uT')
  const uC = gl.getUniformLocation(program, 'uC')
  const uR = gl.getUniformLocation(program, 'uR')
  canvas.classList.add('is-live')

  const still = window.matchMedia?.('(prefers-reduced-motion: reduce)').matches
  const start = performance.now()
  let last = 0
  // The loop stops outright while the window is hidden or the game runs,
  // so the launcher costs the GPU nothing during play.
  const idle = () => document.hidden || document.documentElement.classList.contains('orion-quiet')
    || document.documentElement.classList.contains('orion-away')
  let running = false
  const wake = () => {
    if (running || idle() || !canvas.isConnected) return
    running = true
    requestAnimationFrame(frame)
  }
  document.addEventListener('visibilitychange', wake)
  window.addEventListener('orion-wake', wake)
  const frame = (now: number) => {
    if (!canvas.isConnected || idle()) {
      running = false
      return
    }
    requestAnimationFrame(frame)
    if (now - last < 32) return
    last = now
    const scale = 0.8
    const w = Math.max(2, Math.round(canvas.clientWidth * scale))
    const h = Math.max(2, Math.round(canvas.clientHeight * scale))
    if (canvas.width !== w || canvas.height !== h) {
      canvas.width = w
      canvas.height = h
      gl.viewport(0, 0, w, h)
    }
    gl.uniform2f(uRes, w, h)
    gl.uniform1f(uT, still ? 12 : (now - start) / 1000 + 12)
    gl.uniform2f(uC, w * at.x, h * at.y)
    gl.uniform1f(uR, Math.min(w, h) * at.r)
    gl.drawArrays(gl.TRIANGLES, 0, 3)
  }
  wake()
}
