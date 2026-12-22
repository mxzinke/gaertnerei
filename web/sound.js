// Kurze Töne, direkt erzeugt. Keine Audiodateien nötig.
let ctx = null, out = null, last = 0, run = 0; export const sound = { on: true };
export function wake() { if (!ctx) { const A = window.AudioContext || window.webkitAudioContext; if (!A) return; ctx = new A(); out = ctx.createGain(); out.gain.value = .22; out.connect(ctx.destination); } if (ctx.state !== 'running') ctx.resume().catch(() => {}); }
function tone(f, t, len, type = 'sine', vol = 1, to = f) { const o = ctx.createOscillator(), g = ctx.createGain(), s = ctx.currentTime + t; o.type = type; o.frequency.setValueAtTime(f, s); o.frequency.exponentialRampToValueAtTime(to, s + len); g.gain.setValueAtTime(0, s); g.gain.linearRampToValueAtTime(vol, s + .008); g.gain.exponentialRampToValueAtTime(.001, s + len); o.connect(g).connect(out); o.start(s); o.stop(s + len + .02); }
export function play(e) {
  if (!ctx || !sound.on || ctx.state !== 'running') return; const now = ctx.currentTime; if (e <= 4) { if (now - last < .045) return; run = now - last < .35 ? Math.min(run + 1, 14) : 0; last = now; } const up = 2 ** (run / 12);
  if (e === 1) tone(430 * up, 0, .09, 'triangle', .8, 640 * up); else if (e === 2) tone(330 * up, 0, .08, 'sine', .8, 250 * up); else if (e === 3) { tone(980 * up, 0, .07, 'square', .16); tone(1470 * up, .03, .1, 'sine', .4); } else if (e === 4) tone(700 * up, 0, .05, 'triangle', .5, 520 * up);
  else if (e === 5) [523, 659, 784, 1047, 1319].forEach((f, i) => tone(f, i * .075, .32, 'triangle', .7)); else if (e === 6) { tone(180, 0, .1, 'square', .3, 90); tone(523, .06, .16, 'triangle', .6, 784); } else if (e === 8) [659, 784, 988, 1319, 1568, 1976].forEach((f, i) => tone(f, i * .07, .36, 'triangle', .7)); else if (e === 7) { tone(784, 0, .12, 'sine', .5); tone(1175, .08, .2, 'sine', .5); }
}
