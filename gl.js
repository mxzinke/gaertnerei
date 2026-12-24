// Kleiner WebGL2-Renderer. Liest Instanzen direkt aus dem WASM-Speicher, ein Zeichenaufruf je Modell.
const LIGHT = `
uniform vec3 uSun, uEye; uniform highp sampler2DShadow uShadow; uniform mat4 uSunVP;
float shade(vec3 p, vec3 n) {
  vec4 q = uSunVP * vec4(p + n * .045, 1.); vec3 s = q.xyz * .5 + .5; if (s.x < 0. || s.x > 1. || s.y < 0. || s.y > 1.) return 1.;
  s.z -= .0009; const float e = 1.65 / 2048.; float a = texture(uShadow, s) * 2.;
  a += texture(uShadow, s + vec3(e, e * .4, 0.)); a += texture(uShadow, s + vec3(-e * .4, e, 0.)); a += texture(uShadow, s + vec3(-e, -e * .4, 0.)); a += texture(uShadow, s + vec3(e * .4, -e, 0.)); return a / 6.;
}
vec3 light(vec3 c, vec3 n, vec3 p, float ao, float gloss) {
  float d = dot(n, uSun), lit = clamp((d + .22) / 1.22, 0., 1.); lit *= lit * .35 + .65; float s = d > -.22 ? shade(p, n) : 1.;
  vec3 v = normalize(uEye - p); float up = n.y * .5 + .5;
  vec3 amb = mix(vec3(.58, .43, .35), vec3(.53, .64, .83), up) * ao * ao;
  vec3 col = c * (amb + vec3(1.62, 1.42, 1.09) * lit * s * mix(1., ao, .45));
  float rim = pow(1. - max(dot(n, v), 0.), 3.); col += rim * vec3(.55, .66, .78) * (.10 + .22 * up) * ao * gloss;
  col += pow(max(dot(n, normalize(v + uSun)), 0.), 26.) * s * .10 * gloss; return col;
}
vec3 tone(vec3 c) { c = max(c, 0.); c = mix(c, 1. - exp(-c * 1.25), smoothstep(.55, 1.6, max(c.r, max(c.g, c.b)))); float g = dot(c, vec3(.3, .59, .11)); c = mix(vec3(g), c, 1.08); return pow(clamp(c, 0., 1.), vec3(1. / 2.2)); }`;
const HEAD = '#version 300 es\nprecision highp float; precision highp int;\n';
const VERT = `layout(location=0) in vec3 aP; layout(location=1) in vec4 aN; layout(location=2) in vec4 aC; layout(location=3) in vec4 m0; layout(location=4) in vec4 m1; layout(location=5) in vec4 m2; layout(location=6) in vec4 aT;
uniform mat4 uVP; uniform float uTime;
vec3 place(out vec3 n) { vec4 p = vec4(aP, 1.); vec3 w = vec3(dot(m0, p), dot(m1, p), dot(m2, p)); n = vec3(dot(m0.xyz, aN.xyz), dot(m1.xyz, aN.xyz), dot(m2.xyz, aN.xyz));
  float h = aP.y * (aT.w > 1.5 ? aT.w - 2. : aT.w); w.x += (sin(uTime * 1.7 + m0.w * .9 + m2.w * .5) + sin(uTime * 3.1 + m2.w * 1.7) * .35) * h * .32; w.z += sin(uTime * 1.3 + m0.w * .6) * h * .14; return w; }`;
const SRC = {
  main: [VERT + `out vec3 vP, vN; out vec4 vC; void main() { vec3 n; vP = place(n); vN = n; vec3 c = pow(aC.rgb, vec3(2.2)); vC = vec4(mix(c, c * aT.rgb, step(.5, aN.w)), aC.a); if (aT.w > 1.5) vC.rgb = mix(vec3(1., .36, .0), vec3(1., .74, .06), clamp(dot(c, vec3(.4, .5, .1)) * 1.2 + sin(uTime * 4. + vP.y * 5. + vP.x) * .25, 0., 1.)) * 1.15; gl_Position = uVP * vec4(vP, 1.); }`,
    LIGHT + `in vec3 vP, vN; in vec4 vC; out vec4 o; uniform float uAlpha, uGhost; uniform vec3 uTint; void main() { if (uAlpha < 0.) { o = vec4(.19, .105, .13, vC.a * .48); return; } vec3 n = normalize(vN); if (!gl_FrontFacing) n = -n; vec3 c = vC.rgb; if (uGhost > .5) c = uTint; o = vec4(tone(light(c, n, vP, vC.a, 1.)), uAlpha); if (uAlpha < .5) o.a += pow(1. - abs(dot(n, normalize(uEye - vP))), 2.) * .35; }`],
  depth: [VERT + `void main() { vec3 n; gl_Position = uVP * vec4(place(n), 1.); }`, `void main() {}`],
  ground: [`layout(location=0) in vec2 aP; uniform mat4 uVP; out vec3 vP; void main() { vP = vec3(aP.x, 0., aP.y); gl_Position = uVP * vec4(vP, 1.); }`,
    LIGHT + `in vec3 vP; out vec4 o; uniform sampler2D uMap, uNoise; uniform float uGrid;
    void main() {
      vec2 p = vP.xz; vec4 m = texture(uMap, (p - vec2(-24., -56.)) / vec2(48., 80.)); vec4 n1 = texture(uNoise, p * .031), n2 = texture(uNoise, p * .17), n3 = texture(uNoise, p * .61);
      float px = length(fwidth(p)); float farm = (m.r - .502) * 6.4 + (n2.r - .5) * .22, path = (m.g - .502) * 6.4 + (n2.g - .5) * .3 + (n3.r - .5) * .12; float e = px * 1.2 + .015;
      vec3 wild = mix(vec3(.044, .186, .047), vec3(.092, .255, .048), smoothstep(.3, .7, n1.r * .65 + n2.b * .35)); wild *= .93 + .14 * n3.g;
      vec2 k = floor(p / 2.); float chk = mod(k.x + k.y, 2.); vec3 lawn = mix(vec3(.125, .352, .068), vec3(.152, .394, .078), chk) * (.95 + .10 * n3.g) * (.94 + .12 * n1.g);
      float fa = smoothstep(-e, e, farm); vec3 c = mix(wild, lawn, fa); c *= 1. - .26 * (1. - fa) * smoothstep(-.55, 0., farm);
      vec3 sand = mix(vec3(.44, .266, .119), vec3(.59, .405, .20), n2.r * .6 + n3.r * .4); sand *= 1. - .07 * smoothstep(.68, .74, n3.b) ; float pa = smoothstep(-e, e, path) * step(p.y, 13.9); c *= 1. - .22 * (1. - pa) * smoothstep(-.28, 0., path) * step(p.y, 13.6); sand *= 1. - .18 * (1. - smoothstep(0., .22, path)); c = mix(c, sand, pa);
      if (p.y > 13.4) { float z = p.y;
        vec3 slab = vec3(.38, .335, .286) * (.93 + .12 * texture(uNoise, floor(vec2(p.x / 1.1, z / 1.05)) * .173).r) * (.96 + .08 * n3.r); vec2 j = abs(fract(vec2(p.x / 1.1, (z - 13.62) / 1.05)) - .5); slab *= 1. - .22 * smoothstep(.475, .492, max(j.x, j.y));
        vec3 road = vec3(.074, .089, .113) * (.92 + .16 * n3.r) * (.94 + .12 * n1.b); float dash = step(abs(fract(p.x / 2.6) - .5), .25) * step(abs(z - 18.), .085); road = mix(road, vec3(.62, .59, .5), dash * step(2.1, abs(p.x)));
        // Pflasterfugen am Rand und ein Fussgängerstreifen zum Markt.
        float crossing = (1. - smoothstep(1.25, 1.25 + e, abs(p.x))) * (1. - smoothstep(.16, .16 + e, abs(fract((z - 18.) / .57) - .5) * .57));
        road = mix(road, vec3(.56, .51, .41), crossing * .83);
        road *= .75 + .25 * smoothstep(0., .32, 2.05 - abs(z - 18.));
        vec3 curb = vec3(.52, .49, .43) * (1. - .32 * smoothstep(.46, .5, abs(fract(p.x / 1.1) - .5))); float s = smoothstep(-e, e, z - 13.62); c = mix(c, slab, s); c = mix(c, curb, smoothstep(-e, e, z - 15.72)); c = mix(c, road, smoothstep(-e, e, z - 15.95)); c = mix(c, curb, smoothstep(-e, e, z - 20.05)); c = mix(c, wild, smoothstep(-e, e, z - 20.3)); }
      if (uGrid > 0. && p.y < 9.5 && farm > 0.) { vec2 g = abs(fract(p + .5) - .5); float l = 1. - smoothstep(0., px * 1.4 + .012, min(g.x, g.y)); c = mix(c, vec3(.95, .25, .16), step(.5, texelFetch(uMap, ivec2((floor(p + .5) - vec2(-24., -56.)) * 8.), 0).b) * .22 * uGrid); c = mix(c, vec3(1.), l * .5 * uGrid); }
      o = vec4(tone(light(c, vec3(0., 1., 0.), vP, 1. - m.a * .42, 0.)), 1.); }`],
  decal: [`layout(location=0) in vec2 aP; uniform mat4 uVP; uniform vec4 uRect; out vec2 vQ; void main() { vQ = aP * (uRect.zw * .5 + .1); gl_Position = uVP * vec4(uRect.x + vQ.x, .06, uRect.y + vQ.y, 1.); }`,
    `in vec2 vQ; out vec4 o; uniform vec4 uRect, uCell; uniform float uPaid, uTime; uniform sampler2D uText;
    void main() { vec2 h = uRect.zw * .5, q = abs(vQ) - h + .38; float d = length(max(q, 0.)) + min(max(q.x, q.y), 0.) - .38; float e = fwidth(d) + .004; float in_ = 1. - smoothstep(-e, e, d);
      float f = 1. - smoothstep(-e, e, (h.y - vQ.y) - uPaid * 2. * h.y); vec3 c = mix(vec3(.05, .22, .09), vec3(1., .74, .16), f * .85); float a = in_ * mix(.42, .85, f);
      float per = (abs(vQ.x) / h.x > abs(vQ.y) / h.y ? vQ.y : vQ.x); float dash = smoothstep(.2, .24, abs(fract((per + uTime * .35) / .72) - .5)); float ln = (1. - smoothstep(.045 - e, .045 + e, abs(d + .07))) * dash; c = mix(c, vec3(1.), ln); a = max(a, ln);
      float s = min(uRect.z, min(uRect.w * 1.0, 3.4)) * .98; vec2 t = vQ / s + .5; if (t.x > 0. && t.x < 1. && t.y > 0. && t.y < 1.) { vec4 x = texture(uText, uCell.xy + vec2(t.x, t.y) * uCell.zw); c = mix(c, x.rgb / max(x.a, .001), x.a); a = max(a, x.a); } o = vec4(c, a); }`],
};
const SUN = [-0.47, 0.8, 0.373];

export class Renderer {
  constructor(canvas) {
    this.canvas = canvas; const gl = this.gl = canvas.getContext('webgl2', { antialias: true, alpha: false, powerPreference: 'high-performance', stencil: false });
    if (!gl) throw new Error('WebGL2 fehlt'); this.prog = {};
    for (const k in SRC) {
      const p = gl.createProgram(); [gl.VERTEX_SHADER, gl.FRAGMENT_SHADER].forEach((t, i) => { const s = gl.createShader(t); gl.shaderSource(s, HEAD + SRC[k][i]); gl.compileShader(s); if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw new Error(k + ': ' + gl.getShaderInfoLog(s)); gl.attachShader(p, s); });
      gl.linkProgram(p); if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error(k + ': ' + gl.getProgramInfoLog(p));
      const u = {}; for (let i = 0; i < gl.getProgramParameter(p, gl.ACTIVE_UNIFORMS); i++) { const n = gl.getActiveUniform(p, i).name; u[n] = gl.getUniformLocation(p, n); } this.prog[k] = { p, u };
    }
    const flat = (d) => { const v = gl.createVertexArray(); gl.bindVertexArray(v); gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer()); gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(d), gl.STATIC_DRAW); gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0); return v; };
    this.floor = flat([-70, -90, -70, 60, 70, 60, -70, -90, 70, 60, 70, -90]); this.quad = flat([-1, -1, -1, 1, 1, 1, -1, -1, 1, 1, 1, -1]);
    this.shadowTex = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, this.shadowTex); gl.texStorage2D(gl.TEXTURE_2D, 1, gl.DEPTH_COMPONENT24, 2048, 2048); for (const [k, v] of [[gl.TEXTURE_COMPARE_MODE, gl.COMPARE_REF_TO_TEXTURE], [gl.TEXTURE_COMPARE_FUNC, gl.LEQUAL], [gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]]) gl.texParameteri(gl.TEXTURE_2D, k, v);
    this.shadowFbo = gl.createFramebuffer(); gl.bindFramebuffer(gl.FRAMEBUFFER, this.shadowFbo); gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.TEXTURE_2D, this.shadowTex, 0); gl.drawBuffers([gl.NONE]); gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    this.noise = this.makeNoise(); this.map = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, this.map); gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA8, 384, 640); for (const k of [gl.TEXTURE_WRAP_S, gl.TEXTURE_WRAP_T]) gl.texParameteri(gl.TEXTURE_2D, k, gl.CLAMP_TO_EDGE); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
    this.inst = gl.createBuffer(); this.instCap = 0; this.time = 0; gl.enable(gl.DEPTH_TEST); gl.enable(gl.CULL_FACE); this.stats = { calls: 0, tris: 0 };
  }
  makeNoise() { // kachelbares Rauschen in drei Kanälen
    const gl = this.gl, N = 256, d = new Uint8Array(N * N * 4); let s = 7; const r = () => (s = (s * 16807) % 2147483647) / 2147483647;
    for (let c = 0; c < 3; c++) { const acc = new Float32Array(N * N); let amp = 1, sum = 0; for (let g = 8; g <= 64; g *= 2) { const v = Float32Array.from({ length: g * g }, r); for (let y = 0; y < N; y++) for (let x = 0; x < N; x++) { const fx = x / N * g, fy = y / N * g, ix = fx | 0, iy = fy | 0; let a = fx - ix, b = fy - iy; a = a * a * (3 - 2 * a); b = b * b * (3 - 2 * b); const q = (i, j) => v[(i % g) + (j % g) * g]; acc[x + y * N] += amp * ((q(ix, iy) * (1 - a) + q(ix + 1, iy) * a) * (1 - b) + (q(ix, iy + 1) * (1 - a) + q(ix + 1, iy + 1) * a) * b); } sum += amp; amp *= .55; } for (let i = 0; i < N * N; i++) d[i * 4 + c] = Math.min(255, Math.max(0, ((acc[i] / sum - .5) * 1.7 + .5) * 255)); }
    const t = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, t); gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, N, N, 0, gl.RGBA, gl.UNSIGNED_BYTE, d); gl.generateMipmap(gl.TEXTURE_2D); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR); return t;
  }
  loadModels(buf) {
    const gl = this.gl, h = new Uint32Array(buf, 0, 4); if (h[0] !== 0x31424147) throw new Error('Modelldatei passt nicht'); const n = h[1]; this.models = []; const t = new Uint32Array(buf, 16, n * 4); for (let i = 0; i < n; i++) this.models.push({ v: t[i * 4], nv: t[i * 4 + 1], i: t[i * 4 + 2], n: t[i * 4 + 3] });
    const vo = 16 + n * 16, io = vo + h[2] * 20; this.vb = new DataView(buf, vo, h[2] * 20); this.vao = gl.createVertexArray(); gl.bindVertexArray(this.vao); this.vbo = gl.createBuffer(); gl.bindBuffer(gl.ARRAY_BUFFER, this.vbo); gl.bufferData(gl.ARRAY_BUFFER, new Uint8Array(buf, vo, h[2] * 20), gl.STATIC_DRAW); const ib = gl.createBuffer(); gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, ib);
    // Indizes auf den gemeinsamen Punktpuffer umrechnen, dann muss pro Modell nur der Instanzzeiger wechseln.
    const src = new Uint16Array(buf.slice(io, io + h[3] * 2)), idx = new Uint32Array(h[3]); for (const m of this.models) for (let k = 0; k < m.n; k++) idx[m.i + k] = src[m.i + k] + m.v; gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, idx, gl.STATIC_DRAW);
    gl.vertexAttribPointer(0, 3, gl.FLOAT, false, 20, 0); gl.vertexAttribPointer(1, 4, gl.BYTE, true, 20, 12); gl.vertexAttribPointer(2, 4, gl.UNSIGNED_BYTE, true, 20, 16); for (let i = 0; i < 7; i++) gl.enableVertexAttribArray(i); for (let i = 3; i < 7; i++) gl.vertexAttribDivisor(i, 1);
  }
  upload(data) { const gl = this.gl; gl.bindBuffer(gl.ARRAY_BUFFER, this.inst); if (data.byteLength > this.instCap) { this.instCap = Math.ceil(data.byteLength * 1.5); gl.bufferData(gl.ARRAY_BUFFER, this.instCap, gl.DYNAMIC_DRAW); } gl.bufferSubData(gl.ARRAY_BUFFER, 0, data); }
  draw(d) { const gl = this.gl, m = this.models[d[0]], o = d[1] * 64; for (let i = 0; i < 4; i++) gl.vertexAttribPointer(3 + i, 4, gl.FLOAT, false, 64, o + i * 16); gl.drawElementsInstanced(gl.TRIANGLES, m.n, gl.UNSIGNED_INT, m.i * 4, d[2]); this.stats.calls++; this.stats.tris += m.n / 3 * d[2]; }
  use(k, vp, sunVP, eye) { const gl = this.gl, { p, u } = this.prog[k]; gl.useProgram(p); gl.uniformMatrix4fv(u.uVP, false, vp); if (u.uTime) gl.uniform1f(u.uTime, this.time); if (u.uSun) { gl.uniform3fv(u.uSun, SUN); gl.uniform3fv(u.uEye, eye); gl.uniformMatrix4fv(u.uSunVP, false, sunVP); gl.uniform1i(u.uShadow, 0); } return u; }
  setMap(px) { const gl = this.gl; gl.activeTexture(gl.TEXTURE1); gl.bindTexture(gl.TEXTURE_2D, this.map); gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, 384, 640, gl.RGBA, gl.UNSIGNED_BYTE, px); }
  setAtlas(w, h, cols, rows) { const gl = this.gl; this.atlas = { w, h, cols, rows, tex: gl.createTexture() }; gl.activeTexture(gl.TEXTURE3); gl.bindTexture(gl.TEXTURE_2D, this.atlas.tex); gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA8, w * cols, h * rows); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR); for (const k of [gl.TEXTURE_WRAP_S, gl.TEXTURE_WRAP_T]) gl.texParameteri(gl.TEXTURE_2D, k, gl.CLAMP_TO_EDGE); }
  setCell(i, canvas) { const gl = this.gl, a = this.atlas; gl.activeTexture(gl.TEXTURE3); gl.bindTexture(gl.TEXTURE_2D, a.tex); gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, true); gl.texSubImage2D(gl.TEXTURE_2D, 0, (i % a.cols) * a.w, (i / a.cols | 0) * a.h, gl.RGBA, gl.UNSIGNED_BYTE, canvas); gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false); }
  frame({ inst, draws, vp, sunVP, eye, decals, grid, time, ghostOk }) {
    const gl = this.gl; this.time = time; this.stats = { calls: 0, tris: 0 }; this.upload(inst); const list = []; for (let i = 0; i < draws.length; i += 4) list.push(draws.subarray(i, i + 4));
    gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, null);
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.shadowFbo); gl.viewport(0, 0, 2048, 2048); gl.clear(gl.DEPTH_BUFFER_BIT); gl.bindVertexArray(this.vao); gl.bindBuffer(gl.ARRAY_BUFFER, this.inst); this.use('depth', sunVP); gl.enable(gl.POLYGON_OFFSET_FILL); gl.polygonOffset(1.5, 3); for (const d of list) if (!d[3]) this.draw(d); gl.disable(gl.POLYGON_OFFSET_FILL);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null); gl.viewport(0, 0, this.canvas.width, this.canvas.height); gl.clear(gl.DEPTH_BUFFER_BIT); gl.bindTexture(gl.TEXTURE_2D, this.shadowTex); gl.activeTexture(gl.TEXTURE1); gl.bindTexture(gl.TEXTURE_2D, this.map); gl.activeTexture(gl.TEXTURE2); gl.bindTexture(gl.TEXTURE_2D, this.noise);
    let u = this.use('main', vp, sunVP, eye); gl.uniform1f(u.uAlpha, 1); gl.uniform1f(u.uGhost, 0); for (const d of list) if (!d[3]) this.draw(d);
    u = this.use('ground', vp, sunVP, eye); gl.uniform1i(u.uMap, 1); gl.uniform1i(u.uNoise, 2); gl.uniform1f(u.uGrid, grid); gl.bindVertexArray(this.floor); gl.drawArrays(gl.TRIANGLES, 0, 6);
    gl.enable(gl.BLEND); gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA); gl.depthMask(false);
    if (decals.length) { gl.activeTexture(gl.TEXTURE3); gl.bindTexture(gl.TEXTURE_2D, this.atlas.tex); u = this.use('decal', vp); gl.uniform1i(u.uText, 3); gl.bindVertexArray(this.quad); const a = this.atlas; for (let i = 0; i < decals.length; i += 8) { gl.uniform4f(u.uRect, decals[i], decals[i + 1], decals[i + 2], decals[i + 3]); const c = decals[i + 4]; gl.uniform4f(u.uCell, (c % a.cols) / a.cols, (c / a.cols | 0) / a.rows, 1 / a.cols, 1 / a.rows); gl.uniform1f(u.uPaid, decals[i + 5]); gl.drawArrays(gl.TRIANGLES, 0, 6); } }
    gl.bindVertexArray(this.vao); gl.bindBuffer(gl.ARRAY_BUFFER, this.inst); u = this.use('main', vp, sunVP, eye); gl.disable(gl.CULL_FACE); for (const d of list) if (d[3]) { const g = d[3] === 2, wing = d[0] === this.solidGlass; gl.uniform1f(u.uGhost, g ? 1 : 0); gl.uniform3fv(u.uTint, ghostOk ? [.35, .95, .42] : [1, .2, .12]); gl.uniform1f(u.uAlpha, d[0] === this.contact ? -1 : g ? .62 : wing ? 1 : .2); this.draw(d); } gl.enable(gl.CULL_FACE); gl.depthMask(true); gl.disable(gl.BLEND);
  }
  /** Rendert Modelle als freigestelltes Bild. parts: [[Modell, Matrix(12), Farbe]] */
  icon(parts, size = 192, view = {}) {
    const gl = this.gl, S = size; const data = new Float32Array(parts.length * 16); const lo = [9, 9, 9], hi = [-9, -9, -9]; const { yaw = .42, pitch = .5, fill = .92 } = view; const f = [-Math.sin(yaw) * Math.cos(pitch), -Math.sin(pitch), -Math.cos(yaw) * Math.cos(pitch)], r = [Math.cos(yaw), 0, -Math.sin(yaw)], up = [r[1] * f[2] - r[2] * f[1], r[2] * f[0] - r[0] * f[2], r[0] * f[1] - r[1] * f[0]]; const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    parts.forEach(([m, x = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0], c = [1, 1, 1]], i) => { data.set(x, i * 16); data.set([...c, 0], i * 16 + 12); const o = this.models[m]; for (let k = 0; k < o.nv; k++) { const q = (o.v + k) * 20, p = [0, 4, 8].map(e => this.vb.getFloat32(q + e, true)); const w = [0, 1, 2].map(j => x[j * 4] * p[0] + x[j * 4 + 1] * p[1] + x[j * 4 + 2] * p[2] + x[j * 4 + 3]); [r, up, f].forEach((a, j) => { const t = dot(a, w); lo[j] = Math.min(lo[j], t); hi[j] = Math.max(hi[j], t); }); } });
    const k = 2 * fill / Math.max(hi[0] - lo[0], hi[1] - lo[1]), z = 1.6 / (hi[2] - lo[2]), mid = lo.map((v, i) => (v + hi[i]) / 2); const vp = new Float32Array(16); [[r, k, 0], [up, k, 1], [f, z, 2]].forEach(([a, s, i]) => { for (let j = 0; j < 3; j++) vp[j * 4 + i] = a[j] * s; vp[12 + i] = -mid[i] * s; }); vp[15] = 1; const eye = [0, 1, 2].map(j => -f[j] * 40);
    const ms = gl.createFramebuffer(), rb = [gl.createRenderbuffer(), gl.createRenderbuffer()], out = gl.createFramebuffer(), ro = gl.createRenderbuffer(); gl.bindFramebuffer(gl.FRAMEBUFFER, ms); [[gl.RGBA8, gl.COLOR_ATTACHMENT0], [gl.DEPTH_COMPONENT24, gl.DEPTH_ATTACHMENT]].forEach(([fm, at], i) => { gl.bindRenderbuffer(gl.RENDERBUFFER, rb[i]); gl.renderbufferStorageMultisample(gl.RENDERBUFFER, 4, fm, S, S); gl.framebufferRenderbuffer(gl.FRAMEBUFFER, at, gl.RENDERBUFFER, rb[i]); }); gl.bindFramebuffer(gl.FRAMEBUFFER, out); gl.bindRenderbuffer(gl.RENDERBUFFER, ro); gl.renderbufferStorage(gl.RENDERBUFFER, gl.RGBA8, S, S); gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.RENDERBUFFER, ro);
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.shadowFbo); gl.clear(gl.DEPTH_BUFFER_BIT); gl.bindFramebuffer(gl.FRAMEBUFFER, ms); gl.viewport(0, 0, S, S); gl.clearColor(0, 0, 0, 0); gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT); this.upload(data); gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, this.shadowTex); gl.bindVertexArray(this.vao); gl.bindBuffer(gl.ARRAY_BUFFER, this.inst); const u = this.use('main', vp, new Float32Array(16), eye); gl.uniform1f(u.uAlpha, 1); gl.uniform1f(u.uGhost, 0); parts.forEach((p, i) => this.draw([p[0], i, 1]));
    gl.bindFramebuffer(gl.READ_FRAMEBUFFER, ms); gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, out); gl.blitFramebuffer(0, 0, S, S, 0, 0, S, S, gl.COLOR_BUFFER_BIT, gl.NEAREST); gl.bindFramebuffer(gl.FRAMEBUFFER, out); const px = new Uint8Array(S * S * 4); gl.readPixels(0, 0, S, S, gl.RGBA, gl.UNSIGNED_BYTE, px); gl.bindFramebuffer(gl.FRAMEBUFFER, null); [...rb, ro].forEach(x => gl.deleteRenderbuffer(x)); gl.deleteFramebuffer(ms); gl.deleteFramebuffer(out);
    const c = document.createElement('canvas'); c.width = c.height = S; const g = c.getContext('2d'), im = g.createImageData(S, S); for (let y = 0; y < S; y++) for (let x = 0; x < S; x++) { const a = ((S - 1 - y) * S + x) * 4, b = (y * S + x) * 4, al = px[a + 3]; for (let i = 0; i < 3; i++) im.data[b + i] = al ? Math.min(255, px[a + i] * 255 / al) : 0; im.data[b + 3] = al; } g.putImageData(im, 0, 0); return c;
  }
}
