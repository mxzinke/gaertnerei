// Spielstand dauerhaft auf dem Gerät: zwei abwechselnd beschriebene Plätze in IndexedDB,
// dazu eine Kopie in localStorage, die auch beim plötzlichen Schliessen noch rechtzeitig geschrieben wird.
const KEY = 'gaertnerei-stand'; let db = null, n = 0, chain = Promise.resolve();
const open = () => new Promise((ok, no) => { const r = indexedDB.open('gaertnerei', 1); r.onupgradeneeded = () => r.result.createObjectStore('stand'); r.onsuccess = () => ok(r.result); r.onerror = () => no(r.error); });
const req = r => new Promise((ok, no) => { r.onsuccess = () => ok(r.result); r.onerror = () => no(r.error); });
export const toText = b => { let s = ''; for (const x of b) s += String.fromCharCode(x); return btoa(s); };
export const fromText = t => Uint8Array.from(atob(t), c => c.charCodeAt(0));
/** Alle vorhandenen Stände, neuester zuerst. */
export async function loadAll() {
  const l = []; try { const s = JSON.parse(localStorage.getItem(KEY)); if (s) l.push({ n: s.n, data: fromText(s.d) }); } catch {}
  try { db = await open(); const st = db.transaction('stand').objectStore('stand'); for (const k of ['a', 'b']) { const v = await req(st.get(k)); if (v?.data) l.push(v); } } catch {}
  l.sort((a, b) => b.n - a.n); n = l[0]?.n ?? 0; return l.map(x => x.data);
}
/** Speichert. Liefert false, wenn das Gerät gar nichts annimmt. */
export function save(data) {
  n++; let ok = false; try { localStorage.setItem(KEY, JSON.stringify({ n, d: toText(data) })); ok = true; } catch {}
  if (db) { const v = { n, data, time: Date.now() }, k = n % 2 ? 'a' : 'b'; chain = chain.then(() => req(db.transaction('stand', 'readwrite', { durability: 'strict' }).objectStore('stand').put(v, k))).catch(() => {}); ok = true; } return ok;
}
export async function keep() { try { return await navigator.storage?.persisted?.() || await navigator.storage?.persist?.() || false; } catch { return false; } }
