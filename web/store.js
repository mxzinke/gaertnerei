// Spielstand dauerhaft auf dem Gerät. In IndexedDB liegen zwei abwechselnd beschriebene Plätze und
// frühere Stände (einer je Spieltag, dazu einer vor jedem Neuanfang und jedem Laden). Eine Kopie in
// localStorage wird auch beim plötzlichen Schliessen noch rechtzeitig geschrieben.
const KEY = 'gaertnerei-stand', DAYS = 10, BEFORE = 5;
let db = null, usable = false, idbOk = false, n = 0, slot = 'a', next = null, busy = null;
const wait = ms => new Promise(r => setTimeout(r, ms));
// Safari lässt Anfragen an IndexedDB gelegentlich unbeantwortet, darum die Frist.
const limit = (p, ms) => Promise.race([p, wait(ms).then(() => { throw new Error('IndexedDB antwortet nicht'); })]);
const open = () => new Promise((ok, no) => {
  const r = indexedDB.open('gaertnerei', 1); r.onupgradeneeded = () => r.result.createObjectStore('stand'); r.onerror = () => no(r.error);
  r.onsuccess = () => { const d = r.result; d.onclose = () => { if (db === d) db = null; }; d.onversionchange = () => { d.close(); if (db === d) db = null; }; ok(d); };
});
/** Eine Transaktion. Safari trennt die Verbindung manchmal im Hintergrund, dann wird sie neu aufgebaut. */
async function tx(mode, f) {
  for (let i = 0; ; i++) try {
    const d = db ??= await limit(open(), 4000);
    return await limit(new Promise((ok, no) => { const t = d.transaction('stand', mode, { durability: 'strict' }), r = f(t.objectStore('stand')); t.oncomplete = () => ok(r?.result); t.onabort = t.onerror = () => no(t.error ?? new Error('abgebrochen')); }), 4000);
  } catch (e) { try { db?.close(); } catch {} db = null; if (i > 1) throw e; await wait(150 * (i + 1)); }
}
const all = async () => { let k, v; await tx('readonly', s => { k = s.getAllKeys(); v = s.getAll(); }); return k.result.map((key, i) => ({ key: String(key), ...v.result[i] })); };

export const toText = b => { let s = ''; for (const x of b) s += String.fromCharCode(x); return btoa(s); };
export const fromText = t => Uint8Array.from(atob(t), c => c.charCodeAt(0));

/** Alle vorhandenen Stände, neuester zuerst, danach die früheren. `lost`: IndexedDB liess sich nicht lesen und eine Kopie gibt es auch nicht. */
export async function loadAll() {
  const l = []; let old = []; try { const s = JSON.parse(localStorage.getItem(KEY)); if (s) l.push({ n: s.n, data: fromText(s.d) }); } catch {}
  try {
    const v = (await all()).filter(x => x.data); usable = idbOk = true; const now = v.filter(x => x.key === 'a' || x.key === 'b').sort((a, b) => b.n - a.n);
    l.push(...now); if (now[0]?.key === 'a') slot = 'b'; old = v.filter(x => x.key.startsWith('h-')).sort((a, b) => (b.why === 'tag') - (a.why === 'tag') || b.time - a.time); // „vorher“ sind abgelöste Höfe, darum zuletzt
  } catch (e) { console.warn(e); }
  l.sort((a, b) => b.n - a.n); const lost = !usable && !l.length;
  // Ein Ersatzhof zählt weit unter null, damit der alte gewinnt, sobald er wieder lesbar ist.
  n = l[0]?.n ?? (lost ? -1e9 : 0); return { list: [...l, ...old].map(x => x.data), lost };
}
/** Speichert. Liefert false, wenn das Gerät gar nichts annimmt. */
export function save(data) {
  n++; let ok = false; try { localStorage.setItem(KEY, JSON.stringify({ n, d: toText(data) })); ok = true; } catch {}
  // Ohne gelesenen Bestand wird IndexedDB nicht angefasst, sonst überschriebe ein neuer Hof den alten.
  if (usable) { next = { n, data, time: Date.now() }; busy ??= flush(); } return ok || idbOk;
}
async function flush() {
  while (next) { const v = next; next = null; try { await tx('readwrite', s => { s.put(v, slot); }); idbOk = true; slot = slot === 'a' ? 'b' : 'a'; } catch { idbOk = false; } } busy = null;
}
/** Legt einen Stand zu den früheren. why: 'tag' (höchstens einer je Tag), 'vorher' oder 'unlesbar'. */
export async function stash(why, data, played = 0, earned = 0) {
  if (!usable) return false; const time = Date.now(), d = new Date(time), day = `${d.getFullYear()}-${d.getMonth() + 1}-${d.getDate()}`;
  try {
    const old = (await all()).filter(x => x.key.startsWith('h-')).sort((a, b) => b.time - a.time); if (why === 'tag' && old.some(x => x.why === 'tag' && x.day === day)) return true;
    const drop = old.filter(x => x.why === why).slice((why === 'tag' ? DAYS : BEFORE) - 1);
    await tx('readwrite', s => { s.put({ why, data, played, earned, time, day }, 'h-' + time); for (const x of drop) s.delete(x.key); }); return true;
  } catch (e) { console.warn(e); return false; }
}
export const ready = () => usable && idbOk;
export async function history() { try { return usable ? (await all()).filter(x => x.key.startsWith('h-') && x.why !== 'unlesbar').sort((a, b) => b.time - a.time) : []; } catch { return []; } }
/** Bittet den Browser, die Daten nie von sich aus zu löschen. */
export async function keep() { try { return await navigator.storage?.persisted?.() || await navigator.storage?.persist?.() || false; } catch { return false; } }
/** Nur ein Fenster darf speichern. Das neueste übernimmt, im älteren läuft `lost`. */
export const own = lost => new Promise(ok => {
  if (!navigator.locks) return ok(); setTimeout(ok, 1500);
  navigator.locks.request('gaertnerei', { steal: true }, () => { ok(); return new Promise(() => {}); }).catch(e => { ok(); if (e.name === 'AbortError') lost(); });
});
