// Vortex-City backdrop: a twilight neon metropolis skyline beneath a swirling
// atmospheric vortex, mirrored across coastal water in one fragment shader.
// Dynamically adapts to every palette preset and custom Palette Studio token.
// Capped frame rate, reduced resolution, and zero GPU usage while hidden,
// minimised, or while the game runs.

const VERT = `attribute vec2 p; void main(){ gl_Position = vec4(p, 0., 1.); }`

const FRAG = `precision highp float;
uniform vec2 uRes;
uniform float uT;
uniform vec2 uC;
uniform float uR;
uniform vec3 uBg;
uniform vec3 uGlow;
uniform vec3 uDeep;
uniform vec3 uAccent;
uniform vec3 uEmber;
uniform float uLight;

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

// Procedural skyline layer: returns (height above horizon, column seed, local x within tower).
vec3 buildingLayer(float x, float scale, float seed, float maxH){
  float gx = x * scale + seed;
  float col = floor(gx);
  float lx = fract(gx);
  float rnd = hash1(col + seed * 17.3);
  float h = (.18 + .82 * pow(rnd, 1.35)) * maxH;
  if(rnd > .76 && abs(lx - .5) > .30) h *= .74;
  if(rnd > .90 && abs(lx - .5) < .055) h += maxH * .22;
  float gap = smoothstep(0., .045, lx) * smoothstep(1., .955, lx);
  return vec3(h * gap, rnd, lx);
}

vec3 skyAndVortexDark(vec2 uv, vec2 frag){
  float hz = .24;
  float y = max(uv.y - hz, 0.) / (1. - hz);

  vec3 sky = mix(uDeep * 0.72, uBg, pow(y, .68));
  sky += mix(uEmber, uAccent, .45) * exp(-y * 5.8) * .52;
  sky += uGlow * exp(-y * 2.6) * .24;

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

  sky += uGlow * ribbons * .36;
  sky += mix(uGlow, uAccent, .62) * ring * .58;
  sky += mix(uAccent, vec3(1., .90, .72), .35) * core * .38;

  float strata = fbm(vec2(uv.x * 3.4 + uT * .014, y * 5.5 - uT * .006));
  sky += mix(uEmber, uGlow, y) * pow(strata, 2.6) * exp(-y * 2.2) * .42;

  if(y > .28){
    vec2 sg = frag / 3.4;
    vec2 si = floor(sg);
    float sr = hash2(si);
    if(sr > .987){
      vec2 sc = fract(sg) - .5;
      float tw = .55 + .45 * sin(uT * (1.2 + sr * 4.) + sr * 70.);
      sky += mix(vec3(.96), uGlow, .25) * smoothstep(.32, 0., length(sc)) * tw * (y - .28) * 1.3;
    }
  }
  return sky;
}

vec3 skyAndVortexLight(vec2 uv, vec2 frag){
  float hz = .24;
  float y = max(uv.y - hz, 0.) / (1. - hz);

  vec3 sky = mix(mix(uBg, uAccent, .10), uBg, pow(y, .72));
  vec2 vp = (frag - vec2(uC.x, max(uC.y, uRes.y * .48))) / max(uR, 1.);
  vp.y *= 1.28;
  float r = length(vp);
  float ang = atan(vp.y, vp.x);
  float swirl = sin(ang * 3. - log(r + .18) * 5.2 - uT * .30);
  float swirl2 = cos(ang * 2. + r * 3.6 - uT * .18);
  float clouds = fbm(vp * 1.65 + vec2(uT * .02, -uT * .012));
  float ring = exp(-abs(r - .78) * 2.9) * (.5 + .5 * swirl);
  float ribbons = smoothstep(-.2, .85, swirl * .55 + swirl2 * .45 + clouds * .55) * exp(-r * .85);

  sky = mix(sky, mix(uBg, uGlow, .28), ribbons * .32);
  sky = mix(sky, mix(uBg, uAccent, .24), ring * .36);
  float strata = fbm(vec2(uv.x * 3.1 + uT * .011, y * 5. - uT * .005));
  sky = mix(sky, mix(uBg, uAccent, .14), pow(strata, 2.2) * exp(-y * 2.0) * .28);
  return sky;
}

vec3 renderCityDark(vec2 uv, vec2 frag, float hz){
  vec3 col = skyAndVortexDark(uv, frag);
  float above = uv.y - hz;
  float aspect = uRes.x / max(uRes.y, 1.);
  float wx = (uv.x - .5) * aspect;

  vec3 farB = buildingLayer(wx * .85, 11., 1.7, .17);
  if(above >= 0. && above < farB.x){
    float top = smoothstep(farB.x, farB.x - .012, above);
    vec3 bCol = mix(uDeep * 0.55, uDeep, above / max(farB.x, .001));
    bCol += uAccent * exp(-(farB.x - above) * 55.) * .22;
    col = mix(col, bCol, top * .88);
  }

  vec3 midB = buildingLayer(wx, 16.5, 5.3, .27);
  if(above >= 0. && above < midB.x){
    vec3 bCol = mix(uBg * 1.15 + uDeep * 0.14, uDeep * 0.42 + uBg * 0.65, above / max(midB.x, .001));
    float edge = smoothstep(.14, 0., abs(midB.z - .12));
    bCol += mix(uGlow, uAccent, .45) * edge * .14;
    vec2 wGrid = vec2(midB.z * 9., above * 165.);
    vec2 wId = floor(wGrid);
    vec2 wUv = fract(wGrid);
    float wMask = step(.22, wUv.x) * step(wUv.x, .78) * step(.26, wUv.y) * step(wUv.y, .76);
    float border = smoothstep(.07, .15, midB.z) * smoothstep(.93, .85, midB.z) * smoothstep(midB.x, midB.x - .012, above);
    float lit = hash2(wId + floor(midB.y * 97.));
    float flick = .82 + .18 * sin(uT * (.7 + lit * 2.5) + lit * 40.);
    if(lit > .56){
      vec3 winCol = lit > .80 ? mix(uAccent, vec3(1., .92, .72), .35) : mix(uGlow, uEmber, hash1(lit * 31.));
      bCol += winCol * wMask * border * flick * .85;
    }
    if(midB.y > .84 && abs(midB.z - .5) < .06 && abs(above - midB.x) < .004){
      bCol += uAccent * (.55 + .45 * sin(uT * 3.2 + midB.y * 20.)) * 1.4;
    }
    col = bCol;
  }

  vec3 nearB = buildingLayer(wx * 1.12, 23., 11.9, .145);
  if(above >= 0. && above < nearB.x){
    vec3 bCol = uBg * 0.85 + uDeep * 0.12;
    vec2 wGrid = vec2(nearB.z * 7., above * 190.);
    vec2 wId = floor(wGrid);
    vec2 wUv = fract(wGrid);
    float wMask = step(.25, wUv.x) * step(wUv.x, .74) * step(.3, wUv.y) * step(wUv.y, .72);
    float lit = hash2(wId + nearB.y * 53.);
    if(lit > .68 && nearB.z > .12 && nearB.z < .88){
      bCol += mix(uAccent, uGlow, step(.84, lit)) * wMask * .65;
    }
    col = bCol;
  }

  float hwy = exp(-abs(above - .003) * 260.);
  float streakA = .5 + .5 * sin(wx * 22. - uT * 2.4);
  float streakB = .5 + .5 * sin(wx * 17. + uT * 1.9 + 1.7);
  col += (uAccent * pow(streakA, 4.) + uGlow * pow(streakB, 3.)) * hwy * .75;
  col += mix(uAccent, uGlow, .45) * exp(-abs(above) * 75.) * .18;
  return col;
}

vec3 renderCityLight(vec2 uv, vec2 frag, float hz){
  vec3 col = skyAndVortexLight(uv, frag);
  float above = uv.y - hz;
  float aspect = uRes.x / max(uRes.y, 1.);
  float wx = (uv.x - .5) * aspect;

  vec3 farB = buildingLayer(wx * .85, 11., 1.7, .17);
  if(above >= 0. && above < farB.x){
    float top = smoothstep(farB.x, farB.x - .012, above);
    col = mix(col, mix(uBg * .88, uBg * .93, above / max(farB.x, .001)), top * .82);
  }

  vec3 midB = buildingLayer(wx, 16.5, 5.3, .27);
  if(above >= 0. && above < midB.x){
    vec3 bCol = mix(uBg * .78, uBg * .88, above / max(midB.x, .001));
    vec2 wGrid = vec2(midB.z * 9., above * 165.);
    vec2 wId = floor(wGrid);
    vec2 wUv = fract(wGrid);
    float wMask = step(.22, wUv.x) * step(wUv.x, .78) * step(.26, wUv.y) * step(wUv.y, .76);
    float border = smoothstep(.07, .15, midB.z) * smoothstep(.93, .85, midB.z) * smoothstep(midB.x, midB.x - .012, above);
    float lit = hash2(wId + floor(midB.y * 97.));
    if(lit > .64){
      bCol = mix(bCol, mix(uBg, uAccent, .22), wMask * border * .45);
    }
    col = bCol;
  }

  vec3 nearB = buildingLayer(wx * 1.12, 23., 11.9, .145);
  if(above >= 0. && above < nearB.x){
    col = mix(uBg * .72, uBg * .80, above / max(nearB.x, .001));
  }

  float hwy = exp(-abs(above - .003) * 240.);
  float streak = .5 + .5 * sin(wx * 19. - uT * 1.8);
  col = mix(col, mix(uBg, uAccent, .30), hwy * (.16 + .16 * pow(streak, 3.)));
  return col;
}

void main(){
  vec2 frag = gl_FragCoord.xy;
  vec2 uv = frag / uRes;
  float hz = .24;

  vec3 colDark;
  if(uv.y >= hz){
    colDark = renderCityDark(uv, frag, hz);
  } else {
    float depth = (hz - uv.y) / hz;
    float wave = sin(uv.y * 190. + uT * 2.3 + noise(vec2(uv.x * 9., uv.y * 28. - uT * .6)) * 5.);
    float rippleX = wave * (.003 + depth * .016);
    float mirrorY = hz + (hz - uv.y) * (.82 + .06 * wave);
    vec2 rUv = clamp(vec2(uv.x + rippleX, mirrorY), vec2(0., hz + .001), vec2(1., .995));
    vec3 refl = renderCityDark(rUv, rUv * uRes, hz);
    vec3 waterBase = mix(uDeep * 0.42, uBg * 0.65, pow(depth, .75));
    colDark = mix(refl * mix(vec3(.92), uGlow, .14), waterBase, .32 + .46 * depth);
    float shimmer = pow(max(0., .5 + .5 * wave), 7.) * exp(-depth * 2.4);
    float centerGlow = exp(-abs(uv.x - uC.x / max(uRes.x, 1.)) * 2.8);
    colDark += mix(uGlow, uAccent, .65) * shimmer * (.14 + .38 * centerGlow);
  }
  float vigD = smoothstep(1.22, .28, length((uv - .5) * vec2(1.05, 1.15)));
  colDark *= .58 + .42 * vigD;
  colDark = colDark * .92 / (1. + colDark * .36);
  colDark = pow(max(colDark, 0.), vec3(1.02));

  vec3 col = colDark;
  if(uLight > .001){
    vec3 colLight;
    if(uv.y >= hz){
      colLight = renderCityLight(uv, frag, hz);
    } else {
      float depth = (hz - uv.y) / hz;
      float wave = sin(uv.y * 170. + uT * 1.9 + noise(vec2(uv.x * 8., uv.y * 24. - uT * .5)) * 4.5);
      float rippleX = wave * (.002 + depth * .012);
      float mirrorY = hz + (hz - uv.y) * (.82 + .05 * wave);
      vec2 rUv = clamp(vec2(uv.x + rippleX, mirrorY), vec2(0., hz + .001), vec2(1., .995));
      vec3 reflLight = renderCityLight(rUv, rUv * uRes, hz);
      colLight = mix(reflLight, uBg * .90, .40 + .36 * depth);
    }
    float vigL = smoothstep(1.38, .35, length((uv - .5) * vec2(1.04, 1.1)));
    colLight *= .92 + .08 * vigL;
    col = mix(colDark, clamp(colLight, 0., 1.), uLight);
  }
  gl_FragColor = vec4(col, 1.);
}`

type Vec3 = [number, number, number]

interface ShaderPalette {
  bg: Vec3
  glow: Vec3
  deep: Vec3
  accent: Vec3
  ember: Vec3
  light: number
}

const DEFAULT_EMBER_PALETTE: ShaderPalette = {
  bg: [0.025, 0.010, 0.055],
  glow: [0.66, 0.33, 0.97],
  deep: [0.22, 0.07, 0.42],
  accent: [1.0, 0.67, 0.12],
  ember: [1.0, 0.42, 0.10],
  light: 0,
}

function parseRgb(raw: string, fallback: Vec3): Vec3 {
  const s = raw.trim()
  const hex = /^#([0-9a-f]{6})$/i.exec(s)
  if (hex) {
    const v = hex[1]
    return [
      Number.parseInt(v.slice(0, 2), 16) / 255,
      Number.parseInt(v.slice(2, 4), 16) / 255,
      Number.parseInt(v.slice(4, 6), 16) / 255,
    ]
  }
  const rgb = /^rgba?\(\s*([\d.]+)[,\s]+([\d.]+)[,\s]+([\d.]+)/i.exec(s)
  if (rgb) {
    return [
      Math.max(0, Math.min(1, Number(rgb[1]) / 255)),
      Math.max(0, Math.min(1, Number(rgb[2]) / 255)),
      Math.max(0, Math.min(1, Number(rgb[3]) / 255)),
    ]
  }
  return fallback
}

function boost(c: Vec3, factor: number): Vec3 {
  return [Math.min(1, c[0] * factor), Math.min(1, c[1] * factor), Math.min(1, c[2] * factor)]
}

function boostVibrance(c: Vec3, factor: number): Vec3 {
  const avg = (c[0] + c[1] + c[2]) / 3
  return [
    Math.max(0, Math.min(1, (avg + (c[0] - avg) * factor) * 1.15)),
    Math.max(0, Math.min(1, (avg + (c[1] - avg) * factor) * 1.15)),
    Math.max(0, Math.min(1, (avg + (c[2] - avg) * factor) * 1.15)),
  ]
}

function mixRgb(a: Vec3, b: Vec3, t: number): Vec3 {
  return [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

function readShaderPalette(): ShaderPalette {
  const root = document.documentElement
  const theme = root.dataset.theme
  const hasCustom =
    !!root.style.getPropertyValue('--bg') ||
    !!root.style.getPropertyValue('--border-strong') ||
    !!root.style.getPropertyValue('--accent')
  if (theme === 'ember' && !hasCustom) return DEFAULT_EMBER_PALETTE
  const cs = getComputedStyle(root)
  const bg = parseRgb(cs.getPropertyValue('--bg'), [0.05, 0.05, 0.07])
  const surface = parseRgb(cs.getPropertyValue('--surface'), [0.12, 0.12, 0.15])
  const borderStrong = parseRgb(cs.getPropertyValue('--border-strong'), [0.40, 0.40, 0.48])
  const accent = parseRgb(cs.getPropertyValue('--accent'), [0.9, 0.9, 0.9])
  const warn = parseRgb(cs.getPropertyValue('--warn'), accent)
  const isLight = root.dataset.scheme === 'light' || theme === 'paper' || theme === 'chalk'
  return {
    bg,
    deep: boost(surface, 1.2),
    glow: boostVibrance(borderStrong, 1.45),
    accent,
    ember: mixRgb(accent, warn, 0.42),
    light: isLight ? 1 : 0,
  }
}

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
  const uBg = gl.getUniformLocation(program, 'uBg')
  const uGlow = gl.getUniformLocation(program, 'uGlow')
  const uDeep = gl.getUniformLocation(program, 'uDeep')
  const uAccent = gl.getUniformLocation(program, 'uAccent')
  const uEmber = gl.getUniformLocation(program, 'uEmber')
  const uLight = gl.getUniformLocation(program, 'uLight')
  let palette = readShaderPalette()
  canvas.classList.add('is-live')

  const still = window.matchMedia?.('(prefers-reduced-motion: reduce)').matches
  const start = performance.now()
  let last = 0
  const idle = () => document.hidden || document.documentElement.classList.contains('orion-quiet')
    || document.documentElement.classList.contains('orion-away')
  let running = false
  const drawFrame = (now: number) => {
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
    gl.uniform3fv(uBg, palette.bg)
    gl.uniform3fv(uGlow, palette.glow)
    gl.uniform3fv(uDeep, palette.deep)
    gl.uniform3fv(uAccent, palette.accent)
    gl.uniform3fv(uEmber, palette.ember)
    gl.uniform1f(uLight, palette.light)
    gl.drawArrays(gl.TRIANGLES, 0, 3)
  }
  const wake = () => {
    if (running || idle() || !canvas.isConnected) return
    running = true
    requestAnimationFrame(frame)
  }
  const onTheme = () => {
    palette = readShaderPalette()
    last = 0
    if (canvas.isConnected) drawFrame(performance.now())
    wake()
  }
  document.addEventListener('visibilitychange', wake)
  window.addEventListener('orion-wake', wake)
  window.addEventListener('vc-theme-change', onTheme)
  const frame = (now: number) => {
    if (!canvas.isConnected || idle()) {
      running = false
      return
    }
    requestAnimationFrame(frame)
    if (now - last < 32) return
    last = now
    drawFrame(now)
  }
  drawFrame(performance.now())
  wake()
}
