// Baut das Spiel nach dist/. `node build.mjs serve` startet danach einen lokalen Server,
// `node build.mjs artefakt` legt zusätzlich die Fassung für ein Claude-Artefakt nach dist-artefakt/,
// `node build.mjs pages` testet und veröffentlicht dist/ auf GitHub Pages (Branch gh-pages).
import { execSync } from 'node:child_process'; import { createHash } from 'node:crypto'; import { cpSync, readFileSync, readdirSync, rmSync, writeFileSync, existsSync } from 'node:fs'; import { createServer } from 'node:http'; import { extname, join, normalize } from 'node:path';
execSync('cargo build --release -p engine --target wasm32-unknown-unknown', { stdio: 'inherit' });
rmSync('dist', { recursive: true, force: true }); cpSync('web', 'dist', { recursive: true }); cpSync('target/wasm32-unknown-unknown/release/engine.wasm', 'dist/engine.wasm');
const files = readdirSync('dist', { recursive: true, withFileTypes: true }).filter(f => f.isFile() && f.name !== 'sw.js').map(f => join(f.parentPath, f.name).slice(5).replaceAll('\\', '/')).sort();
const h = createHash('sha256'); for (const f of files) h.update(f).update(readFileSync(join('dist', f))); const v = 'gaertnerei-' + h.digest('hex').slice(0, 12);
writeFileSync('dist/sw.js', readFileSync('web/sw.js', 'utf8').replace('__VERSION__', v).replace('__FILES__', JSON.stringify(['./', ...files.filter(f => f !== 'index.html')]))); console.log(v, files.length, 'Dateien');
if (process.argv[2] === 'serve') { const T = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.css': 'text/css', '.wasm': 'application/wasm', '.png': 'image/png', '.webmanifest': 'application/manifest+json', '.woff2': 'font/woff2' }; const port = +process.argv[3] || 8080; createServer((q, s) => { const p = join('dist', normalize(decodeURIComponent(new URL(q.url, 'http://x').pathname)).replace(/^(\.\.[/\\])+/, '')); const f = p.endsWith('/') || p === 'dist' ? join(p, 'index.html') : p; if (!existsSync(f)) return s.writeHead(404).end(); s.writeHead(200, { 'content-type': T[extname(f)] ?? 'application/octet-stream', 'cache-control': 'no-cache' }).end(readFileSync(f)); }).listen(port, () => console.log(`http://localhost:${port}`)); }
if (process.argv[2] === 'artefakt') { // Dort gibt es weder Service Worker noch normale Downloads.
  rmSync('dist-artefakt', { recursive: true, force: true }); cpSync('dist', 'dist-artefakt', { recursive: true, filter: f => !/sw\.js$|webmanifest$|icons$/.test(f) });
  const page = readFileSync('dist/index.html', 'utf8').replace('</title>', `</title>\n<meta name="claude:search" content="Gemütliches 3D-Gärtnereispiel von schräg oben für Tablets im Hochformat: Blumen, Getreide und Tiere ernten, am Stand an Kunden verkaufen, Fliessbänder bauen, Helfer einstellen und den Hof Feld für Feld vergrössern. Idle-Arcade- und Farmspiel, gesteuert per Touch.">`)
    .replace(/<link rel="(manifest|icon|apple-touch-icon)".*\n/g, '').replace('<script type="module" src="main.js">', `<script>
window.GAME_NO_SW = true;
window.GAME_DOWNLOAD = async (filename, data) => { try { await (await window.claude?.use('downloads'))?.save({ filename, data }); } catch (e) { console.warn(e); } };
</script>
<script type="module" src="main.js">`);
  writeFileSync('dist-artefakt/index.html', page); console.log('dist-artefakt fertig');
}
if (process.argv[2] === 'pages') {
  execSync('cargo test --release -p engine', { stdio: 'inherit' }); const run = c => execSync(c, { cwd: 'dist', stdio: 'inherit' }), at = execSync('git rev-parse --short HEAD').toString().trim(), url = execSync('git remote get-url origin').toString().trim();
  writeFileSync('dist/.nojekyll', ''); run('git init -q -b gh-pages'); run('git add -A'); run(`git commit -qm "Spiel vom Stand ${at}"`); run(`git push -f ${url} gh-pages`); rmSync('dist/.git', { recursive: true });
}
