import { Renderer } from './gl.js';
import { MESH } from './mesh.js';
import * as store from './store.js';
import { sound, wake, play } from './sound.js';

const $ = id => document.getElementById(id), UNITS = ['Mio.', 'Mrd.', 'Bio.', 'Brd.', 'Trill.', 'Trd.', 'Quadr.', 'Qdrd.', 'Quint.', 'Qntd.', 'Sext.', 'Sxtd.'];
/** 12'345, ab einer Million kurz: 1,23 Mio. */
const num = n => {
  n = Math.floor(n); if (n < 1e6) return n.toLocaleString('de-CH'); const e = Math.floor(Math.log10(n) + 1e-9), k = Math.floor(e / 3) - 2;
  if (k >= UNITS.length) { const m = Math.floor(n / 10 ** e * 100 + 1e-6) / 100; return m.toFixed(2).replace('.', ',') + ' · 10' + [...String(e)].map(c => '⁰¹²³⁴⁵⁶⁷⁸⁹'[c]).join(''); }
  const v = n / 1000 ** (k + 2), d = v < 10 ? 2 : v < 100 ? 1 : 0; return (Math.floor(v * 10 ** d + 1e-6) / 10 ** d).toFixed(d).replace('.', ',') + ' ' + UNITS[k];
};
const stage = $('stage'), canvas = $('c');
const ITEMS = ['I_TULIP', 'I_SUN', 'I_WHEAT', 'I_TOMATO', 'I_LAV', 'I_PUMPKIN', 'I_EGG', 'I_MILK', 'I_FLOUR', 'I_BREAD', 'I_APPLE', 'I_HONEY', 'I_CAKE', 'I_STRAW', 'I_WOOL', 'I_GRAPE', 'I_JUICE', 'I_OAT'];
const NAMES = ['Tulpen', 'Sonnenblumen', 'Weizen', 'Tomaten', 'Lavendel', 'Kürbisse', 'Eier', 'Milch', 'Mehl', 'Brot', 'Äpfel', 'Honig', 'Torten', 'Erdbeeren', 'Wolle', 'Trauben', 'Traubensaft', 'Hafer'];
const SITES = [['Tulpen', 'I_TULIP'], ['Sonnenblumen', 'I_SUN'], ['Weizen', 'I_WHEAT'], ['Tomaten', 'I_TOMATO'], ['Hühner', 'hen'], ['Lavendel', 'I_LAV'], ['Kühe', 'cow'], ['Mühle', 'mill'], ['Kürbisse', 'I_PUMPKIN'], ['Hafer', 'I_OAT'], ['Bäckerei', 'BAKERY'], ['Äpfel', 'tree'], ['Konditorei', 'PATISSERIE'], ['Bienen', 'HIVE'], ['Erdbeeren', 'I_STRAW'], ['Schafe', 'sheep'], ['Trauben', 'I_GRAPE'], ['Kelterei', 'PRESS']];
/** Ware je Standort. */
const SITE_ITEM = [0, 1, 2, 3, 6, 4, 7, 8, 5, 17, 9, 10, 12, 11, 13, 14, 15, 16];
const PLOTS = [null, [1], ['Helfer', 'helper'], [2], ['Kassier', 'REGISTER'], ['Grösserer Stand', 'STAND_S'], [3], ['Mehr Land', 'K_FIELD'], [4], [5], ['Noch grösser', 'STAND_S'], ['Mehr Land', 'K_FIELD'], [6], [7], ['Mehr Land', 'K_FIELD'], [8], [9], ['Lieferwagen', 'VAN'], ['Mehr Land', 'K_FIELD'], [10], [11], ['Riesiger Stand', 'STAND_S'], ['Mehr Land', 'K_FIELD'], [12], [13], ['Wiese rechts', 'K_FIELD'], [14], [15], ['Weinhang links', 'K_FIELD'], [16], [17], ['Hofladen', 'SHOP_1'], ['Markthalle', 'SHOP_2'], ['Feinkosthaus', 'SHOP_3']].map(p => p && (p.length === 1 ? SITES[p[0]] : p));
/** Tiere und ihr Futter je Stall, dazu die Maschinen. Die Felder für Ausbauten folgen hinter den Bauplätzen. */
const HERD = { 4: ['Hühnern', 'Weizen'], 6: ['Kühen', 'Hafer'], 13: ['Bienenvölkern'], 15: ['Schafen', 'Hafer'] }, MACHINE = [7, 10, 12, 17];
const SITE_PLOT = PLOTS.length; PLOTS.push(...SITES);
const HINTS = ['', 'Lauf durch die Blumen. Geerntet wird von selbst.', 'Bring die Ernte hinter die Theke.', 'Hol dir das Geld neben der Theke.', 'Bleib auf dem markierten Feld stehen, um es zu kaufen.', 'Sammle, was über dem Wagen steht, und bring es zum Ladeplatz.', 'Der Lieferwagen ist da. Tippe unten auf einen Auftrag.', 'Hühner fressen Weizen. Bring ihn vor den Stall.'];
const GEAR = [['Korb', 'K_BASKET', v => `Platz für ${v} Waren`], ['Sichel', 'K_SICKLE', v => `Erntet ${v.toFixed(1).replace('.', ',')} m weit`], ['Stiefel', 'K_BOOTS', v => `Tempo ${Math.round(v)} %`]];
const TOOLS = [['Fliessband', 'belt', 15], ['Lagerkiste', 'CRATE', 150], ['Regner', 'sprinkler', 90], ['Vogel\u00ADscheuche', 'SCARECROW', 0], ['Abreissen', 'K_TRASH', null]];

/* ---- Laden ---- */
const fail = t => { $('boot').classList.remove('off'); $('boot').firstElementChild.textContent = t; };
const wasmUrl = window.GAME_WASM ?? 'engine.wasm', modelUrl = window.GAME_MODELS ?? 'models.bin';
const get = async u => { const r = await fetch(u); if (!r.ok) throw new Error(u); return r.arrayBuffer(); };
let W, gl, mem;
try {
  const [bin, models] = await Promise.all([get(wasmUrl), get(modelUrl), document.fonts.load('800 40px Grandstander').catch(() => {})]);
  W = (await WebAssembly.instantiate(bin, {})).instance.exports; mem = W.memory; gl = new Renderer(canvas); gl.loadModels(models);
} catch (e) { console.error(e); fail(String(e.message).includes('WebGL2') ? 'Dieser Browser kann die 3D-Grafik nicht anzeigen (WebGL2 fehlt).' : 'Das Spiel konnte nicht geladen werden. Prüfe die Verbindung und lade die Seite neu.'); throw e; }
const f32 = (p, n) => new Float32Array(mem.buffer, p, n), u32 = (p, n) => new Uint32Array(mem.buffer, p, n), u8 = (p, n) => new Uint8Array(mem.buffer, p, n);
gl.solidGlass = MESH.WING; gl.contact = MESH.CONTACT;

const seed = () => (Math.random() * 2 ** 32) >>> 0; W.start(seed());
const restore = d => { const p = W.buffer(d.length); u8(p, d.length).set(d); return W.load(seed()) === 1; };
let saveOff = false, saveOk = true, stopped = false;
/** Hält das Spiel an und zeigt eine Meldung, ein Tippen lädt neu. */
const halt = t => { saveOff = stopped = true; fail(t); $('boot').onclick = () => location.reload(); };
await store.own(() => halt('Das Spiel läuft jetzt in einem anderen Fenster. Tippe hier, um in diesem weiterzuspielen.'));
{
  const { list, lost } = await store.loadAll(), again = 'gaertnerei-nochmal'; let tried = true; try { tried = !!sessionStorage.getItem(again); if (lost) sessionStorage.setItem(again, '1'); else sessionStorage.removeItem(again); } catch {}
  if (lost && !tried) { halt('Der Spielstand lässt sich gerade nicht lesen. Tippe hier, um es noch einmal zu versuchen.'); await new Promise(() => {}); }
  const i = list.findIndex(d => { try { return restore(d); } catch { return false; } }); if (i < 0) W.start(seed());
  if (i > 0 || i < 0 && list.length) await store.stash('unlesbar', list[0]);
}
const snapshot = () => { const n = W.save(); return u8(W.buffer_ptr(), n).slice(); };
const save = () => { if (!saveOff) saveOk = store.save(snapshot()); }, stash = why => store.stash(why, snapshot(), W.played(), W.earned());
if (W.played() > 60) stash('tag');

/* ---- Bilder aus den 3D-Modellen ---- */
const at = (x, y, z, s = 1) => [s, 0, 0, x, 0, s, 0, y, 0, 0, s, z], lin = h => [16, 8, 0].map(s => ((h >> s & 255) / 255) ** 2.2);
const SKIN = lin(0xf8c9a4);
const SPECIAL = {
  helper: [[['HEAD', at(0, 0, 0), SKIN], ['HAIR_UNDER', at(0, 0, 0), lin(0x5d3825)], ['HAT_CAP', at(0, .403, -.015), lin(0xffc531)], ['TORSO_STRIPE', at(0, -.5, 0), lin(0x4fae5a)], ['APRON', at(0, -.5, 0), lin(0x2f8f55)]], { yaw: .31, pitch: .055, fill: .96 }],
  hen: [[['HEN_BODY', at(0, 0, 0)], ['HEN_HEAD', at(0, .5, .17)], ['HEN_LEG', at(.08, .16, 0)], ['HEN_LEG', at(-.08, .16, 0)]], { yaw: .75, pitch: .25 }],
  sheep: [[['SHEEP_BODY', at(0, 0, 0)], ['SHEEP_HEAD', at(0, .8, .36)], ...[[-.15, .24], [.15, .24], [-.15, -.24], [.15, -.24]].map(([x, z]) => ['SHEEP_LEG', at(x, .38, z)])], { yaw: .7, pitch: .25 }], SCARECROW: [[['SCARECROW', at(0, 0, 0)]], { yaw: .3, pitch: .12, fill: .96 }],
  cow: [[['COW_HEAD', at(0, 0, 0)]], { yaw: .45, pitch: .2 }], mill: [[['MILL', at(0, 0, 0)], ['SAILS', at(0, 3.38, 1.3, .92)]], { yaw: .35, pitch: .2 }],
  belt: [[['BELT', at(0, 0, 0)], ['CHEVRON', at(0, .385, -.2)], ['CHEVRON', at(0, .385, .25)]], { yaw: .9, pitch: .65 }], sprinkler: [[['SPRINKLER', at(0, 0, 0)], ['SPR_HEAD', at(0, .75, 0)]], {}],
  tree: [[['APPLE_TREE', at(0, 0, 0)], ['APPLES', at(0, 0, 0)]], { yaw: .4, pitch: .45 }],
  gold: [[['TULIP', at(0, 0, 0, 1.3), lin(0xffc531)]], { yaw: .2, pitch: .3 }], CROW: [[['CROW', at(0, 0, 0)]], { yaw: .6, pitch: .2 }],
  flowers: [[['SUNFLOWER', at(0, 0, 0)], ['TULIP', at(-.36, 0, .22, 1.15), lin(0xf4456c)], ['TULIP', at(.36, 0, .24, 1.05), lin(0xffffff)]], { yaw: .2, pitch: .3 }],
  COIN: [[['COIN', at(0, 0, 0)]], { yaw: .32, pitch: .22, fill: .98 }], K_SICKLE: [[['K_SICKLE', at(0, 0, 0)]], { yaw: -.3, pitch: .18, fill: .94 }], K_HAMMER: [[['K_HAMMER', at(0, 0, 0)]], { yaw: .4, pitch: .2 }], K_FIELD: [[['K_FIELD', at(0, 0, 0)]], { yaw: .5, pitch: .5 }], I_SUN: [[['I_SUN', at(0, 0, 0)]], { yaw: .3, pitch: .95 }],
};
for (const k of [1, 2, 3]) SPECIAL['SHOP_' + k] = [[['STAND_XL', at(0, 0, 0)], ['SHOP_' + k, at(0, 0, 0)]], { yaw: .5, pitch: .3, fill: .98 }];
const icons = {}, icon = (k, size = 176) => icons[k + size] ??= (() => { const [parts, view] = SPECIAL[k] ?? [[[k, at(0, 0, 0)]], { yaw: .5, pitch: .5 }]; const c = gl.icon(parts.map(([m, x, t]) => [MESH[m], x, t]), size, view); c.url = c.toDataURL(); return c; })();
const src = k => icon(k).url; window.__icon = icon;
$('money').firstElementChild.src = src('COIN');
stage.style.setProperty('--coin', `url("${src('COIN')}")`); $('load').firstElementChild.src = src('K_BASKET'); $('bGear').firstElementChild.src = src('K_BOOTS'); $('bHelp').firstElementChild.src = src('helper'); $('bSort').firstElementChild.src = src('flowers'); $('bBuild').firstElementChild.src = src('K_HAMMER');

/* ---- Beschriftung der Bauplätze ---- */
gl.setAtlas(320, 320, 8, 7); const plotText = [];
function drawPlot(i, price) {
  if (plotText[i] === price) return; plotText[i] = price; const c = drawPlot.c ??= Object.assign(document.createElement('canvas'), { width: 320, height: 320 }), g = c.getContext('2d'); g.clearRect(0, 0, 320, 320); const [name, k] = PLOTS[i];
  if (price < 0) { g.globalAlpha = .9; g.drawImage(icon('CRATE'), 90, 40, 140, 140); g.globalAlpha = 1; g.textAlign = 'center'; g.lineJoin = 'round'; g.strokeStyle = '#1d4428'; g.fillStyle = '#fff'; g.lineWidth = 9; g.font = '800 46px Grandstander'; g.strokeText('Ladeplatz', 160, 246); g.fillText('Ladeplatz', 160, 246); return gl.setCell(i, c); }
  if (i >= SITE_PLOT) { // kleines Feld: nur Pluszeichen, Bild und Preis, dafür gross
    const t = num(price); g.drawImage(icon(k), 104, 0, 190, 190); g.textAlign = 'center'; g.lineJoin = 'round'; g.strokeStyle = '#1d4428'; g.fillStyle = '#fff'; g.lineWidth = 16; g.font = '800 130px Grandstander'; g.strokeText('+', 66, 140); g.fillText('+', 66, 140);
    let s = 116; do g.font = `800 ${s}px Grandstander`; while (g.measureText(t).width > 290 && s-- > 40); g.strokeText(t, 160, 292); g.fillText(t, 160, 292); return gl.setCell(i, c);
  }
  g.drawImage(icon(k), 82, 6, 156, 156); g.textAlign = 'center'; g.lineJoin = 'round'; g.strokeStyle = '#1d4428'; g.fillStyle = '#fff'; g.lineWidth = 11; g.font = '800 72px Grandstander'; g.strokeText(num(price), 160, 226); g.fillText(num(price), 160, 226); let s = 40; g.lineWidth = 8; do g.font = `700 ${s}px Grandstander`; while (g.measureText(name).width > 296 && s-- > 20); g.strokeText(name, 160, 280); g.fillText(name, 160, 280); gl.setCell(i, c);
}

/* ---- Anzeige ---- */
let quality = 1, building = false, zoom = 1, hudKey = '', hud = {};
const APPLE = (u => /iPad|iPhone/.test(u) || /Macintosh/.test(u) && navigator.maxTouchPoints > 1)(navigator.userAgent), app = () => matchMedia('(display-mode: standalone),(display-mode: fullscreen)').matches || !!navigator.standalone;
/** Auf dem Home-Bildschirm meldet iPadOS die Höhe ohne Statusleiste. Das Spielfeld reicht trotzdem bis zum Rand, die Bedienung bleibt, wo sie war. */
function fit() {
  const tall = matchMedia('(orientation:portrait)').matches, sw = tall ? Math.min(screen.width, screen.height) : Math.max(screen.width, screen.height), sh = tall ? Math.max(screen.width, screen.height) : Math.min(screen.width, screen.height), gap = sh - innerHeight;
  const on = (APPLE && app() || window.__fit) && innerWidth === sw && gap > 0 && gap <= 60; const k = on ? gap + 'px' : '0px'; if (stage.style.getPropertyValue('--gap') === k) return; stage.style.setProperty('--gap', k);
}
function size() { fit(); const w = stage.clientWidth, h = stage.clientHeight, d = Math.min(devicePixelRatio || 1, 2) * quality; canvas.width = Math.round(w * d); canvas.height = Math.round(h * d); W.resize(w, h); }
new ResizeObserver(size).observe(stage); size();
const readHud = () => { const h = f32(W.hud(), 100); return { n: h[0], cap: h[1], hint: h[2], stockCap: h[3], helpers: h[4], hired: h[5] > 0, gear: [h[6], h[7], h[8]], help: Array.from({ length: 18 }, (_, i) => [h[9 + i * 2], h[10 + i * 2]]), open: Array.from({ length: 18 }, (_, i) => h[45 + i] > 0), stock: Array.from({ length: 18 }, (_, i) => h[63 + i]), level: Array.from({ length: 18 }, (_, i) => h[81 + i]), fame: h[99] }; };
function showHud() {
  hud = readHud(); const m = W.money(), hint = building || openSheet ? 0 : hud.hint; const k = [m, hud.n, hud.cap, hint, hud.hired, hud.open[2], hud.fame, building, openSheet].join(); if (k === hudKey) return; hudKey = k;
  $('money').lastElementChild.textContent = num(m); $('load').lastElementChild.textContent = `${hud.n}/${hud.cap}`; $('load').classList.toggle('max', hud.n >= hud.cap); $('hint').hidden = !hint; $('hint').textContent = HINTS[hint]; $('bHelp').hidden = !hud.hired; $('bBuild').hidden = !hud.open[2]; $('bSort').hidden = !hud.open[2]; $('dock').hidden = building || !!openSheet; if (openSheet && openSheet !== 'menu') refreshSheet();
}
const pool = new Map(); let stampNo = 0;
function showLabels() {
  $('over').classList.toggle('slim', W.shop_stage() > 0); stampNo++; const k = Math.min(1, Math.max(.55, stage.clientWidth / (15.2 * zoom) / 44)).toFixed(2); // kleiner, wenn weit herausgezoomt
  const n = W.label_count(), l = f32(W.labels(), n * 8);
  for (let i = 0; i < n; i++) {
    const o = i * 8, kind = l[o], key = kind + '-' + l[o + 5]; let e = pool.get(key);
    if (!e) { const el = document.createElement('div'); if (kind === 6) { el.className = 'edge'; el.append(document.createElement('i')); const im = new Image(); im.src = src(['CROW', 'hen', 'gold'][l[o + 3]]); im.alt = ''; el.append(im); } else if (kind === 1 || kind === 4) { el.className = kind === 4 ? 'bubble order' : 'bubble'; const im = new Image(); im.src = src(ITEMS[l[o + 3]]); im.alt = ''; el.append(im, document.createElement('span')); } else if (kind === 5) { el.className = 'bubble pay'; const im = new Image(); im.src = src('COIN'); im.alt = ''; el.append(im, document.createElement('span')); el.lastChild.textContent = num(l[o + 3]); } else if (kind === 7) { el.className = 'offer'; const im = new Image(), q = PLOTS[l[o + 3]]; im.src = src(q[1]); im.alt = ''; el.append(im, document.createElement('span')); el.lastChild.textContent = 'Stand ausbauen'; el.onclick = () => { wake(); sheet('gear'); }; } else if (kind === 2) { el.className = 'float'; el.textContent = '+' + num(l[o + 3]); } else { el.className = 'full'; el.textContent = 'Band endet hier'; } $('over').append(el); pool.set(key, e = { el, v: null, w: null }); }
    e.stamp = stampNo; if (kind === 4) { const s = l[o + 4]; if (e.v !== s) e.el.lastElementChild.textContent = e.v = s; } if (kind === 1) { if (e.v !== l[o + 4]) e.el.lastElementChild.textContent = e.v = l[o + 4]; if (e.w !== l[o + 6]) e.el.classList.toggle('none', !(e.w = l[o + 6])); } else if (kind === 2) e.el.style.opacity = l[o + 6];
    if (kind === 6) { e.el.style.transform = `translate3d(${l[o + 1].toFixed(1)}px,${l[o + 2].toFixed(1)}px,0) translate(-50%,-50%)`; e.el.firstChild.style.transform = `rotate(${l[o + 4].toFixed(2)}rad)`; continue; }
    e.el.style.transform = `translate3d(${l[o + 1].toFixed(1)}px,${l[o + 2].toFixed(1)}px,0) translate(-50%,-100%) scale(${k})`;
  }
  for (const [id, e] of pool) if (e.stamp !== stampNo) { e.el.remove(); pool.delete(id); }
}

/* ---- Menüs ---- */
let openSheet = null; const sheet = k => { for (const s of ['gear', 'sorts', 'help', 'menu', 'perks']) $(s).classList.toggle('open', s === k); openSheet = k; hudKey = ''; if (k) refreshSheet(); if (k === 'menu') menu(); if (k === 'perks') perks(); };
document.querySelectorAll('.close').forEach(b => b.onclick = () => sheet(null)); $('bGear').onclick = () => sheet('gear'); $('bHelp').onclick = () => sheet('help'); $('bSort').onclick = () => sheet('sorts'); $('bMenu').onclick = () => { if (building) setBuild(false); sheet(openSheet === 'menu' ? null : 'menu'); };
let sheetKey = '';
function refreshSheet() {
  const m = W.money(); if (openSheet === 'gear') {
    const h = GEAR.map(([n, k, f], i) => { const l = hud.gear[i], c = W.gear_price(i); return `<div class="row"><img src="${src(k)}" alt=""><div><b>${n}, Stufe ${l + 1}</b><small>${f(W.gear_value(i, l))}${c ? `<br>Nächste Stufe: ${f(W.gear_value(i, l + 1))}` : ''}</small></div><button class="act${c ? ' price' : ''}" data-g="${i}" aria-label="${c ? n + ' verbessern für ' + num(c) : n + ' fertig'}" ${!c || c > m ? 'disabled' : ''}>${c ? num(c) : 'Fertig'}</button></div>`; }).join(''), t = standRow(m) + shopRow(m) + h + crateRow(m); if (t !== sheetKey) $('gearRows').innerHTML = sheetKey = t;
  } else if (openSheet === 'sorts') {
    $('fame').textContent = hud.fame ? `Ruf ${num(hud.fame)}: alles bringt ${num(W.fame_bonus() * 100)} % mehr. Jeder Auftrag am Lieferwagen steigert ihn, Eilaufträge doppelt.` : 'Veredelte Sorten bringen mehr Geld. Jede 25. Stufe verdoppelt den Preis.';
    const own = NAMES.map((n, i) => [n, i]).filter(([, i]) => SITE_ITEM.some((it, s) => it === i && hud.open[s])).reverse();
    const h = own.map(([n, i]) => {
      const l = hud.level[i], c = W.level_price(i), left = 25 - l % 25, s = SITE_ITEM.indexOf(i), q = W.site_menu(s);
      return `<div class="row"><img src="${src(ITEMS[i])}" alt=""><div><b>${n}, Stufe ${l + 1}</b><small>${num(W.item_price(i, 0))} pro Stück, danach ${num(W.item_price(i, 1))}<br>${left === 1 ? 'Nächste Stufe verdoppelt den Preis' : `Preis verdoppelt sich in ${left} Stufen`}<br>${siteText(s)}</small><i class="bar"><i style="width:${(l % 25) * 4}%"></i></i></div><div class="two"><button class="act price" data-l="${i}" aria-label="${n} veredeln für ${num(c)}" ${!c || c > m ? 'disabled' : ''}><span><small>Veredeln</small>${c ? num(c) : 'Fertig'}</span></button>${q ? `<button class="act price" data-s="${s}" ${q > m ? 'disabled' : ''}><span><small>${MACHINE.includes(s) ? 'Schneller' : 'Düngen'}</small>${num(q)}</span></button>` : ''}</div></div>`;
    }).join(''); if (h !== sheetKey) { const t = $('sortRows').scrollTop; $('sortRows').innerHTML = sheetKey = h; $('sortRows').scrollTop = t; }
  } else if (openSheet === 'help') {
    const c = W.helper_cost(); $('hire').hidden = !c; $('hire').disabled = c > m; $('hire').textContent = `Einstellen ${num(c)}`; $('hire').classList.add('price');
    const h = Array.from({ length: hud.helpers }, (_, i) => { const [job, lv] = hud.help[i], t = W.train_cost(i); const jobs = SITES.map(([n, k], j) => hud.open[j] ? `<button data-h="${i}" data-j="${j}" aria-pressed="${job === j}" aria-label="${n}"><img src="${src(k)}" alt=""></button>` : '').join(''); return `<div class="row"><img src="${src('helper')}" alt=""><div><b>${SITES[job] ? SITES[job][0] : 'Macht Pause'}, Stufe ${lv + 1}</b><div class="jobs">${jobs}<button data-h="${i}" data-j="255" aria-pressed="${job === 255}">Pause</button></div></div><button class="act${t ? ' price' : ''}" data-t="${i}" ${!t || t > m ? 'disabled' : ''}>${t ? 'Schulen ' + num(t) : 'Profi'}</button></div>`; }).join(''), t = truckRow(m) + h; if (t !== sheetKey) $('helpRows').innerHTML = sheetKey = t;
  }
}
/** Wie weit ein Standort ausgebaut ist. */
function siteText(s) {
  const l = W.site_level(s); if (HERD[s]) return `${l + 1} von ${W.site_max(s)} ${HERD[s][0]}${HERD[s][1] ? `, Futter: ${HERD[s][1]}` : ''}`;
  if (MACHINE.includes(s)) return l ? `Arbeitet ${l * 10} % schneller` : 'Lässt sich beschleunigen'; return l < 2 ? `Beet ${l + 1} von 3 Teilen bepflanzt` : l > 2 ? `Dünger: wächst ${(l - 2) * 10} % schneller` : 'Ganz bepflanzt, Dünger hilft weiter';
}
/** Nächster Ausbau des Stands. Ab dem Hofladen gibt es ihn nur hier, der Stand wird an Ort und Stelle umgebaut. */
function standRow(m) {
  const i = W.stand_next(); if (i < 0) return ''; const c = W.stand_price(), ok = W.stand_ready(), [n, k] = PLOTS[i], shop = i >= 31;
  return `<div class="row"><img src="${src(k)}" alt=""><div><b>${shop ? (i === 31 ? 'Stand' : SHOPS[W.shop_stage()]) + ' wird zu' + (i === 31 ? 'm Hofladen' : i === 32 ? 'r Markthalle' : 'm Feinkosthaus') : n}</b><small>${ok ? `${shop ? 'Umbau an Ort und Stelle: ' : ''}${W.stand_spots(1)} statt ${W.stand_spots(0)} Kunden nebeneinander${shop ? ', alles bringt 5 % mehr' : ''}.` : i === 5 ? 'Kauf zuerst das Weizenfeld.' : 'Kauf zuerst mehr Land.'}</small></div><button class="act price" data-stand="1" aria-label="${n} für ${num(c)}" ${!ok || c > m ? 'disabled' : ''}>${num(c)}</button></div>`;
}
/** Laden im Ausrüstungsblatt: endlos einrichten. */
const SHOPS = ['', 'Hofladen', 'Markthalle', 'Feinkosthaus'];
function crateRow(m) {
  if (!hud.open[2]) return ''; const c = W.crate_price(), v = W.crate_cap();
  return `<div class="row"><img src="${src('CRATE')}" alt=""><div><b>Lagerkisten, Stufe ${W.crate_level() + 1}</b><small>Jede Kiste fasst ${v} von jeder Ware${c ? `<br>Nächste Stufe: ${v + 15}` : ''}</small></div><button class="act${c ? ' price' : ''}" data-crate="1" aria-label="${c ? 'Alle Lagerkisten vergrössern für ' + num(c) : 'Lagerkisten fertig'}" ${!c || c > m ? 'disabled' : ''}>${c ? num(c) : 'Fertig'}</button></div>`;
}
function shopRow(m) {
  const k = W.shop_stage(); if (!k) return ''; const c = W.shop_price();
  return `<div class="row"><img src="${src('SHOP_' + k)}" alt=""><div><b>${SHOPS[k]}, Einrichtung Stufe ${W.shop_level() + 1}</b><small>Alles bringt ${num(W.shop_bonus())} % mehr. Jede Stufe legt 5 % dazu.</small></div><button class="act${c ? ' price' : ''}" data-shop="1" aria-label="Laden einrichten für ${num(c)}" ${!c || c > m ? 'disabled' : ''}>${c ? num(c) : 'Fertig'}</button></div>`;
}
/** Wer belädt den Lieferwagen? */
function truckRow(m) {
  const k = W.truck_mode(); if (!k) return ''; const c = W.driver_cost();
  const text = k === 1 ? 'Du nimmst Aufträge an und belädst ihn selbst. Das zahlt am besten.' : k === 2 ? `Der Fahrer holt bis zu ${W.driver_load()} Waren vom Stand und verkauft sie für 15 % mehr. Lagerkisten vergrössern die Ladung.` : 'Der Lieferwagen kommt nicht mehr.';
  const b = (v, t, off = false) => `<button data-truck="${v}" aria-pressed="${k === v}" ${off ? 'disabled' : ''}>${t}</button>`;
  return `<div class="row"><img src="${src('VAN')}" alt=""><div><b>Lieferwagen</b><small>${text}</small><div class="jobs">${b(1, 'Selbst')}${b(2, c ? `Fahrer ${num(c)}` : 'Fahrer', c > m)}${b(3, 'Aus')}</div></div></div>`;
}
const act = f => { f(); hud = readHud(); hudKey = ''; if (openSheet) refreshSheet(); save(); };
$('gearRows').onclick = e => { const b = e.target.closest('[data-g]'); if (b) act(() => W.buy_gear(+b.dataset.g)); if (e.target.closest('[data-shop]')) act(() => W.shop_up()); if (e.target.closest('[data-crate]')) act(() => W.crate_up()); if (e.target.closest('[data-stand]')) act(() => { if (W.buy_stand()) sheet(null); }); };
$('sortRows').onclick = e => { const b = e.target.closest('[data-l]'); if (b) act(() => W.level_up(+b.dataset.l)); const s = e.target.closest('[data-s]'); if (s) act(() => W.site_buy(+s.dataset.s)); };
$('hire').onclick = () => act(() => W.hire());
$('helpRows').onclick = e => { const t = e.target.closest('[data-t]'), j = e.target.closest('[data-j]'), v = e.target.closest('[data-truck]'); if (v) act(() => +v.dataset.truck === 2 && W.driver_cost() ? W.hire_driver() : W.set_truck(v.dataset.truck - 1)); if (t) act(() => W.train(+t.dataset.t)); if (j) act(() => W.assign(+j.dataset.h, +j.dataset.j)); };
let fps = 0, wipe = false, older = null, note = '';
const DAY = 864e5, lastFile = () => { try { return +localStorage.getItem('gaertnerei-sicherung') || 0; } catch { return 0; } };
const date = t => new Date(t).toLocaleDateString('de-CH', { day: 'numeric', month: 'long' }), clock = t => new Date(t).toLocaleTimeString('de-CH', { hour: '2-digit', minute: '2-digit' });
const span = t => { const h = Math.floor(t / 3600); return `${h ? h + ' Std. ' : ''}${Math.floor(t / 60) % 60} Min.`; };
/** Punkt am Menü, wenn nach einer Stunde Spielzeit seit über einer Woche keine Datei gesichert wurde. */
const remind = () => $('bMenu').classList.toggle('due', W.played() > 3600 && Date.now() - lastFile() > 7 * DAY);
async function menu() {
  const kept = await store.keep(), f = lastFile(), row = (t, d, b) => `<div class="row"><div><b>${t}</b><small>${d}</small></div>${b}</div>`, btn = (m, t, c = 'quiet') => `<button class="act ${c}" data-m="${m}">${t}</button>`;
  const place = !saveOk ? 'Dieses Gerät lässt das Speichern gerade nicht zu. Sichere den Stand als Datei.'
    : APPLE && !app() && !window.GAME_NO_SW ? 'Safari löscht den Stand, wenn du eine Weile nicht spielst. Tippe hier auf Sichern, leg das Spiel über Teilen auf den Home-Bildschirm und hol den Stand dort mit Laden zurück.'
    : kept ? 'Wird laufend gespeichert. Der Browser räumt ihn nicht von sich aus auf.' : app() || window.GAME_NO_SW ? 'Wird laufend auf diesem Gerät gespeichert.' : 'Wird laufend gespeichert. Leg das Spiel auf den Home-Bildschirm, damit der Browser den Stand nicht aufräumt.';
  $('menuRows').innerHTML = row('Ton', 'Geräusche beim Ernten und Verkaufen', btn('sound', sound.on ? 'Ein' : 'Aus')) + row('Spielstand', place, '')
    + row('Sicherung', note || (f ? `Zuletzt am ${date(f)} als Datei gesichert.` : 'Noch keine Datei gesichert.') + ' Nur eine Datei übersteht auch das Löschen des Spiels.', btn('export', 'Sichern', W.played() > 3600 && Date.now() - f > 7 * DAY ? '' : 'quiet') + btn('import', 'Laden'))
    + row('Frühere Stände', 'Ein Stand je Spieltag und vor jedem Neuanfang', btn('older', older ? 'Ausblenden' : 'Zeigen'))
    + (older ? older.map((o, i) => row(`${date(o.time)}, ${clock(o.time)}`, `${span(o.played)} gespielt, ${num(o.earned)} verdient${o.why === 'vorher' ? ', vor einem Wechsel' : ''}`, `<button class="act quiet" data-o="${i}">Zurückholen</button>`)).join('') || row('Noch keine', 'Der erste kommt beim nächsten Start dazu.', '') : '')
    + row('Neu anfangen', wipe ? (store.ready() ? 'Der jetzige Hof kommt zu den früheren Ständen.' : 'Der jetzige Hof wird gelöscht. Das lässt sich nicht rückgängig machen.') : 'Beginnt mit einem leeren Hof', (wipe ? btn('wipeNo', 'Behalten') : '') + btn('wipe', 'Neu anfangen', wipe ? 'warn' : 'quiet'))
    + `<div class="row"><div><small>${span(W.played())} gespielt, ${num(W.earned())} verdient, Ruf ${num(W.orders())}<br><span id="fps"></span></small></div></div>`;
}
/** Stand als Datei. Auf Touchgeräten über das Teilen-Menü, dort heisst das Ziel „In Dateien sichern“. */
async function exportFile() {
  const d = new Date(), name = `gaertnerei-${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}.txt`, text = store.toText(snapshot());
  const done = () => { try { localStorage.setItem('gaertnerei-sicherung', Date.now()); } catch {} note = ''; remind(); };
  if (window.GAME_DOWNLOAD) { await window.GAME_DOWNLOAD(name, text); return done(); }
  const file = new File([text], name, { type: 'text/plain' });
  if (matchMedia('(pointer:coarse)').matches && navigator.canShare?.({ files: [file] })) try { await navigator.share({ files: [file] }); return done(); } catch (e) { if (e.name === 'AbortError') return; }
  const a = document.createElement('a'); a.href = URL.createObjectURL(file); a.download = name; a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 60000); done();
}
/** Ersetzt den Hof. Der jetzige wandert vorher zu den früheren Ständen. */
async function swap(data) {
  const now = snapshot(), p = W.played(), m = W.earned(); let ok = false; try { ok = restore(data); } catch {} if (!ok) { restore(now); return false; }
  if (p > 60) await store.stash('vorher', now, p, m); size(); applyZoom(); plotText.length = 0; save(); older = null; note = ''; sheet(null); return true;
}
$('menuRows').onclick = async e => {
  const o = e.target.closest('[data-o]'); if (o) { if (!await swap(older[+o.dataset.o].data)) { note = 'Dieser Stand lässt sich nicht lesen. Dein jetziger Hof ist unverändert.'; menu(); } return; }
  const m = e.target.closest('[data-m]')?.dataset.m; if (!m) return; const sure = wipe; wipe = false; note = '';
  if (m === 'sound') { sound.on = !sound.on; try { localStorage.setItem('gaertnerei-ton', sound.on ? '1' : '0'); } catch {} }
  if (m === 'export') await exportFile(); if (m === 'import') $('file').click(); if (m === 'older') older = older ? null : await store.history();
  if (m === 'wipe') { if (sure) { if (W.played() > 60) await stash('vorher'); W.start(seed()); size(); applyZoom(); save(); older = null; plotText.length = 0; return sheet(null); } wipe = true; } menu();
};
$('file').onchange = async e => { const f = e.target.files[0]; e.target.value = ''; if (!f) return; let ok = false; try { ok = await swap(store.fromText((await f.text()).trim())); } catch {} if (!ok) { note = 'Diese Datei ist keine gültige Sicherung. Dein jetziger Hof ist unverändert.'; menu(); } };
try { sound.on = localStorage.getItem('gaertnerei-ton') !== '0'; } catch {}

/* ---- Baumodus ---- */
const SCARE = 3, WRECK = 4, INFO = ['', 'Lagert Ware. Am Band nimmt sie Überschuss auf, neben der Futterpalette füttert sie die Tiere.', 'Im Ring wächst alles 60 % schneller.', 'Im Ring verscheucht sie acht Krähen, dann ruht sie 45 Sekunden. Läufst du vorbei, steht sie sofort wieder.']; let tool = 0; $('tools').innerHTML = TOOLS.map(([n, k, c], i) => `<button class="tool" data-t="${i}" aria-pressed="${!i}"><img src="${src(k)}" alt="">${n}<small>${c ? num(c) : 'Geld zurück'}</small></button>`).join('');
function setBuild(on) { building = on; W.build_mode(+on); $('build').classList.toggle('open', on); hudKey = ''; if (on) buildInfo(); else save(); }
function buildInfo() {
  const s = W.build_state(), sc = W.tool_cost(SCARE), sb = $('tools').children[SCARE]; sb.hidden = !sc; sb.lastElementChild.textContent = num(sc); $('tools').children[1].lastElementChild.textContent = num(W.tool_cost(1)); const c = W.build_cost(), n = W.build_len(), ends = tool === 0 && s === 1 ? W.build_ends() : 3;
  $('cost').textContent = s === 0 ? ['Zieh mit dem Finger eine Strecke vom Beet zur Theke. Zwei Finger verschieben die Ansicht.', INFO[1] + ' Tippe auf ein freies Feld.', INFO[2] + ' Tippe auf ein freies Feld neben einem Beet.', INFO[3] + ' Tippe auf ein freies Feld neben einem Beet.', 'Tippe auf das, was weg soll.'][tool] : s === 2 ? 'Hier ist kein Platz.' : s === 3 ? `Kostet ${num(c)}. Dafür fehlt noch Geld.` : s === 4 ? 'Zieh weiter, um die Strecke zu legen.' : s === 5 ? 'Abreissen und Geld zurückbekommen?' : s === 6 ? 'Hier steht nichts zum Abreissen.' : s === 7 ? (tool === SCARE ? 'Mehr als zehn Vogelscheuchen gehen nicht.' : 'Mehr als 20 Lagerkisten gehen nicht.') : tool === 1 ? `Kostet ${num(c)}. ${W.build_ends() > 1 ? 'Steht an der Futterpalette: füllt sie von selbst nach.' : W.build_ends() ? 'Steht am Band: nimmt Überschuss auf und legt ihn zurück, wenn er fehlt.' : 'Ohne Band daneben bringen und holen Helfer und du die Ware.'} Kunden kaufen 10 % mehr.` : INFO[tool] ? `Kostet ${num(c)}. ${INFO[tool]}` : tool ? `Kostet ${num(c)}.` : `${n} Felder für ${num(c)}. ${!(ends & 1) ? 'Der Anfang liegt an keinem Beet oder Stall.' : !(ends & 2) ? 'Das Ende führt noch nirgends hin.' : 'Passt.'}`;
  $('ok').disabled = s !== 1 && s !== 5; $('ok').textContent = tool === WRECK ? 'Abreissen' : 'Bauen'; $('undo').disabled = !n; $('undo').hidden = tool !== 0;
}
$('bBuild').onclick = () => setBuild(true); $('buildX').onclick = () => setBuild(false); $('undo').onclick = () => { W.build_undo(); buildInfo(); }; $('ok').onclick = () => { W.build_commit(); buildInfo(); save(); };
$('tools').onclick = e => { const b = e.target.closest('.tool'); if (!b) return; tool = +b.dataset.t; W.build_tool(tool); for (const q of $('tools').children) q.setAttribute('aria-pressed', q === b); buildInfo(); };

/* ---- Eingabe: ein Finger läuft oder baut, zwei Finger zoomen und verschieben ---- */
const fingers = new Map(), stick = $('stick'), keys = new Set(), R = 48; let joy = null, pinch = null;
const applyZoom = () => W.zoom(zoom); try { zoom = +localStorage.getItem('gaertnerei-zoom') || 1; } catch {} applyZoom();
const joyOff = () => { joy = null; stick.style.display = 'none'; };
canvas.addEventListener('pointerdown', e => {
  wake(); if (openSheet) sheet(null); try { canvas.setPointerCapture(e.pointerId); } catch {} fingers.set(e.pointerId, [e.clientX, e.clientY]);
  if (fingers.size === 2) { joyOff(); const [a, b] = [...fingers.values()]; pinch = { d: Math.hypot(a[0] - b[0], a[1] - b[1]), z: zoom, x: (a[0] + b[0]) / 2, y: (a[1] + b[1]) / 2 }; return; } if (fingers.size > 2) return;
  if (building) { W.build_touch(e.clientX, e.clientY, 1); buildInfo(); } else { joy = { id: e.pointerId, x: e.clientX, y: e.clientY, dx: 0, dy: 0 }; stick.style.cssText = `display:block;left:${e.clientX}px;top:${e.clientY}px`; stick.firstElementChild.style.transform = ''; }
});
canvas.addEventListener('pointermove', e => {
  if (!fingers.has(e.pointerId)) return; fingers.set(e.pointerId, [e.clientX, e.clientY]);
  if (pinch) { if (fingers.size < 2) return; const [a, b] = [...fingers.values()], d = Math.hypot(a[0] - b[0], a[1] - b[1]), x = (a[0] + b[0]) / 2, y = (a[1] + b[1]) / 2; zoom = Math.min(1.7, Math.max(.7, pinch.z * pinch.d / Math.max(d, 20))); applyZoom(); if (building) W.build_pan(x - pinch.x, y - pinch.y); pinch.x = x; pinch.y = y; return; }
  if (building) { W.build_touch(e.clientX, e.clientY, 0); buildInfo(); return; } if (joy?.id !== e.pointerId) return;
  let x = e.clientX - joy.x, y = e.clientY - joy.y; const l = Math.hypot(x, y); if (l > R * 1.6) { const k = (l - R * 1.6) / l; joy.x += x * k; joy.y += y * k; x -= x * k; y -= y * k; stick.style.left = joy.x + 'px'; stick.style.top = joy.y + 'px'; } const m = Math.min(1, R / (Math.hypot(x, y) || 1)); joy.dx = x * m / R; joy.dy = y * m / R; stick.firstElementChild.style.transform = `translate(${x * m}px,${y * m}px)`;
});
const up = e => { fingers.delete(e.pointerId); if (joy?.id === e.pointerId) joyOff(); if (!fingers.size && pinch) { pinch = null; try { localStorage.setItem('gaertnerei-zoom', zoom); } catch {} } }; for (const n of ['pointerup', 'pointercancel']) canvas.addEventListener(n, e => up(e));
canvas.addEventListener('wheel', e => { zoom = Math.min(1.7, Math.max(.7, zoom * (1 + e.deltaY * .001))); applyZoom(); }, { passive: true });
const DIR = { ArrowUp: [0, -1], KeyW: [0, -1], ArrowDown: [0, 1], KeyS: [0, 1], ArrowLeft: [-1, 0], KeyA: [-1, 0], ArrowRight: [1, 0], KeyD: [1, 0] };
addEventListener('keydown', e => { if (e.key === 'Escape') { if (building) setBuild(false); else sheet(null); } if (DIR[e.code] && !e.ctrlKey && !e.metaKey) { keys.add(e.code); wake(); e.preventDefault(); } }); addEventListener('keyup', e => keys.delete(e.code)); addEventListener('blur', () => { keys.clear(); joyOff(); fingers.clear(); pinch = null; });
for (const n of ['contextmenu', 'gesturestart', 'dblclick']) document.addEventListener(n, e => e.preventDefault());

/* ---- Herausforderungen: Ziele, Schwung, Runde, Aufträge, Vorteile ---- */
for (const k of ['K_STAR', 'K_SWIRL', 'K_CLOCK', 'K_SCARE', 'K_CLOVER']) SPECIAL[k] = [[[k, at(0, 0, 0)]], { yaw: .28, pitch: .2, fill: .94 }];
const GOALS = [i => [ITEMS[i], NAMES[i] + ' ernten'], () => ['gold', 'Gold finden'], () => ['CROW', 'Krähen verjagen'], () => ['VAN', 'Aufträge'], () => ['K_CLOCK', 'Eilaufträge'], () => ['K_SWIRL', 'Voller Schwung'], null, () => ['hen', 'Huhn einfangen'], () => ['K_BASKET', 'Selbst verkaufen']];
const PERKS = [['Grosser Korb', 'K_BASKET', 'Drei Plätze mehr im Korb'], ['Langer Atem', 'K_SWIRL', 'Schwung hält eine halbe Sekunde länger'], ['Erntelohn', 'COIN', 'Schwung zahlt ein Viertel mehr'], ['Glücksklee', 'K_CLOVER', 'Goldpflanzen wachsen häufiger'], ['Goldhändler', 'gold', 'Gold bringt 30 % mehr'], ['Gute Uhr', 'K_CLOCK', '15 % mehr Eilzeit'], ['Grosskunden', 'VAN', 'Aufträge zahlen 20 % mehr'], ['Flinke Helfer', 'helper', 'Helfer laufen 6 % schneller'], ['Stammkundschaft', 'REGISTER', 'Alle Preise steigen um 10 %'], ['Krähenschreck', 'K_SCARE', 'Krähen fliehen früher vor dir und verlieren mehr Geld'], [''], ['Guter Boden', 'K_FIELD', 'Alles wächst 6 % schneller']];
let fun = null; const put = (el, h) => { if (el._h !== h) el.innerHTML = el._h = h; };
$('swing').firstElementChild.src = src('K_SWIRL');
const jobRow = (l, step) => { let h = ''; for (let i = 0; i < l.length; i += step) { const left = step === 3 ? l[i + 1] - l[i + 2] : l[i + 1]; h += `<span class="${left ? '' : 'ok'}"><img src="${src(ITEMS[l[i]])}" alt="${NAMES[l[i]]}">${left || '✓'}</span>`; } return h; };
function showFun() {
  const f = fun = f32(W.fun(), 88), idle = building || !!openSheet;
  // Ziele und Sterne
  let h = f[6] ? `<button class="rank new" id="bPerk"><img src="${src('K_STAR')}" alt="">Vorteil wählen</button>` : `<div class="rank"><img src="${src('K_STAR')}" alt="Sterne"><b>${f[3]}/${f[4]}</b><i class="bar"><i style="width:${f[3] / f[4] * 100}%"></i></i></div>`;
  for (let i = 0; i < 3; i++) { const o = 22 + i * 5; if (f[o] < 0) continue; const [k, t] = GOALS[f[o]](f[o + 1]); h += `<div class="goal"><img src="${src(k)}" alt=""><div>${t}<i class="bar"><i style="width:${f[o + 2] / f[o + 3] * 100}%"></i></i></div><b>${num(f[o + 2])}/${num(f[o + 3])}</b></div>`; }
  $('goals').hidden = idle || f[22] < 0; put($('goals'), h);
  // Schwung
  const s = $('swing'); s.hidden = idle || f[0] + f[2] === 0; s.className = 's' + f[0]; for (let i = 0; i < 4; i++) s.children[1].children[i].style.setProperty('--f', i < f[0] ? 1 : i === f[0] ? f[2].toFixed(2) : 0); s.style.setProperty('--h', f[1].toFixed(2)); s.lastElementChild.textContent = f[0] ? '+' + Math.round(f[0] * 35 * (1 + .25 * f[12])) + ' %' : '';
  // Aufträge
  h = ''; if (f[37]) { const q = f[38] / (f[39] || 1); h = `<div class="job on${f[38] > 0 ? '' : ' late'}"><div class="want">${jobRow(f.subarray(42, 42 + f[41] * 3), 3)}</div><div class="pay"><img src="${src('COIN')}" alt="">${num(W.order_reward() * (f[38] > 0 ? 2 : 1))}</div><button class="act quiet" data-back="1" aria-label="Auftrag zurückgeben">✕</button><i class="bar"><i style="width:${(q * 100).toFixed(0)}%"></i></i></div>`; }
  else for (let k = 0; k < f[54]; k++) { const o = 55 + k * 11; h += `<button class="job" data-job="${k}"><div class="want">${jobRow(f.subarray(o + 3, o + 3 + f[o + 2] * 2), 2)}</div><div class="pay"><img src="${src('COIN')}" alt="">${num(W.offer_pay(k))}</div><small><img src="${src('K_CLOCK')}" alt="">${f[o + 1]} s: doppelt</small></button>`; }
  $('jobs').hidden = idle || !h; put($('jobs'), h);
}
$('goals').onclick = e => { if (e.target.closest('#bPerk')) sheet('perks'); };
$('jobs').onclick = e => { const k = e.target.closest('[data-job]'), b = e.target.closest('[data-back]'); wake(); if (k) act(() => W.accept(+k.dataset.job)); if (b) act(() => W.give_up()); };
function perks() {
  const f = f32(W.fun(), 88); if (!f[6]) return sheet(null);
  $('perkCards').innerHTML = [0, 1, 2].map(k => { const [n, i, t] = PERKS[f[7 + k]], l = f[10 + f[7 + k]]; return `<button class="card" data-k="${k}"><img src="${src(i)}" alt=""><b>${n}</b><small>${t}</small><em>${l ? `Stufe ${l + 1}` : 'Neu'}</em></button>`; }).join('');
  const own = PERKS.map(([n], i) => f[10 + i] ? `${n} ${f[10 + i]}` : '').filter(Boolean); $('perkOwn').textContent = own.length ? 'Du hast: ' + own.join(', ') : 'Vorteile gelten für immer und lassen sich stapeln.';
}
$('perkCards').onclick = e => { const b = e.target.closest('[data-k]'); if (b) { act(() => W.choose(+b.dataset.k)); perks(); } };
/** Kurze Meldungen oben. Neues wird einmal erklärt. */
const NEWS = {
  1: (n, old) => ['CROW', old ? `${n} Krähen im Beet!` : 'Krähen fressen dein Beet! Lauf hin und verjag sie.'], 2: n => ['CROW', `Alle ${n} Krähen verjagt!`], 3: n => ['CROW', `${n} Krähen haben sich satt gefressen.`],
  4: old => ['hen', old ? 'Ein Huhn ist ausgebüxt!' : 'Ein Huhn ist ausgebüxt! Fang es ein, es hat Goldeier dabei.'], 5: () => ['hen', 'Gefangen! Zwei Goldeier für dich.'],
  9: n => ['K_STAR', `Ziel erreicht: ${n} ${n === 1 ? 'Stern' : 'Sterne'}`], 10: n => ['VAN', `Auftrag erledigt, ${n} Ruf`], 11: n => ['K_CLOCK', `In der Eilzeit! Doppelter Lohn, ${n} Ruf`], 12: () => ['K_STAR', 'Neuer Rang! Oben links wartet ein Vorteil.'], 13: () => ['CROW', 'Eine Krähe hat dein Gold gefressen!'],
  14: old => ['SCARECROW', old ? 'Eine Vogelscheuche ruht sich aus.' : 'Eine Vogelscheuche ist müde. Bald steht sie wieder. Läufst du vorbei, steht sie sofort.'], 15: () => ['SCARECROW', 'Die Vogelscheuchen haben alle Krähen vertrieben!'],
};
const BAD = [3, 13];
function showNews() {
  for (let p; (p = W.news());) { const [k, a, b] = f32(p, 3), [i, t] = NEWS[k](a, b), el = document.createElement('div'); el.className = 'toast' + (BAD.includes(k) ? ' bad' : ''); el.innerHTML = `<img src="${src(i)}" alt=""><span>${t}</span>`; const box = $('toasts'); while (box.children.length > 1) box.firstChild.remove(); box.append(el); setTimeout(() => el.remove(), t.length > 40 ? 5200 : 2600); }
}

/* ---- Hauptschleife ---- */
let last = performance.now(), time = 0, saveT = 0, fN = 0, fT = 0, slow = 0, grid = 0, plotT = 0;
function tick(now) {
  if (stopped) return;
  const raw = (now - last) / 1000; last = now; const dt = Math.min(raw, .1); time += dt;
  let x = joy?.dx ?? 0, y = joy?.dy ?? 0; for (const k of keys) { x += DIR[k][0]; y += DIR[k][1]; } const l = Math.hypot(x, y); if (l > 1) { x /= l; y /= l; } W.input(x, y);
  W.frame(dt); const gm = W.ground_map(); if (gm) gl.setMap(u8(gm, 384 * 640 * 4)); const dn = W.decal_count(), dc = f32(W.decals(), dn * 8);
  if (now - plotT > 90) { plotT = now; for (let i = 0; i < dn; i++) drawPlot(dc[i * 8 + 4], dc[i * 8 + 6]); }
  grid += ((building ? 1 : 0) - grid) * Math.min(1, dt * 8); const s = building ? W.build_state() : 0;
  gl.frame({ inst: f32(W.instances(), W.instance_count() * 16), draws: u32(W.draws(), W.draw_count() * 4), vp: f32(W.view_matrix(), 16), sunVP: f32(W.sun_matrix(), 16), eye: f32(W.eye(), 3), decals: dc, grid: grid < .01 ? 0 : grid, time, ghostOk: s === 1 || s === 4 });
  for (let e; (e = W.event());) { play(e); if (e === 3) { const m = $('money'); m.classList.remove('bump'); void m.offsetWidth; m.classList.add('bump'); } if (e === 5 || e === 6 || e === 8 || e === 12) saveT = 99; }
  showHud(); showFun(); showNews(); showLabels(); if ((saveT += raw) > 8) { saveT = 0; save(); }
  // Auflösung senken, wenn das Gerät nicht mitkommt
  if (raw < .25) { fN++; fT += raw; } if (fT > 2) { fps = Math.round(fN / fT); const el = $('fps'); if (el) el.textContent = `${fps} Bilder pro Sekunde, ${gl.stats.calls} Zeichenaufrufe, ${Math.round(gl.stats.tris / 1000)}k Dreiecke`; slow = fps < 52 ? slow + 1 : 0; if (slow > 1 && quality > .55) { quality = Math.max(.55, quality - .15); slow = 0; size(); } fN = fT = 0; }
  requestAnimationFrame(tick);
}
document.addEventListener('visibilitychange', () => { if (document.hidden) save(); else { if (!stopped && W.played() > 60) stash('tag'); last = performance.now(); fN = fT = 0; } }); addEventListener('pagehide', save);
canvas.addEventListener('webglcontextlost', e => { e.preventDefault(); save(); saveOff = true; }); canvas.addEventListener('webglcontextrestored', () => location.reload());
window.__game = { W, gl, save, get hud() { return readHud(); } };
$('top').hidden = false; remind(); setInterval(remind, 60000); if (!stopped) requestAnimationFrame(t => { last = t; tick(t); $('boot').classList.add('off'); }); addEventListener('pointerup', () => { wake(); store.keep(); }, { once: true });
if ('serviceWorker' in navigator && !window.GAME_NO_SW && (location.protocol === 'https:' || ['localhost', '127.0.0.1'].includes(location.hostname))) navigator.serviceWorker.register('sw.js').catch(() => {});
