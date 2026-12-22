# Meine Gärtnerei

Gärtnerei-Aufbauspiel fürs Tablet im Hochformat. Läuft als PWA komplett offline, der Spielstand bleibt auf dem Gerät.

## Starten

```sh
node build.mjs serve        # baut nach dist/ und startet http://localhost:8080
cargo test --release -p engine
cargo run --release -p bake # nur nötig, wenn sich 3D-Modelle ändern
```

Voraussetzung: Rust mit `wasm32-unknown-unknown` und Node. Keine npm-Pakete.

`node build.mjs artefakt` legt zusätzlich `dist-artefakt/` an: die Fassung für die private Claude-Seite, ohne Service Worker und damit ohne Offline-Modus.

Für die Installation auf dem Tablet muss `dist/` über HTTPS ausgeliefert werden. Es sind nur statische Dateien.

## Aufbau

| Ordner | Inhalt |
| --- | --- |
| `engine/` | Rust, wird zu WASM. `world.rs` feste Daten und Preise, `game.rs` Spielregeln und Spielstand, `render.rs` Kamera, Animation und Instanzen, `lib.rs` Schnittstelle zum Browser |
| `bake/` | Rust-Werkzeug, das alle 3D-Modelle aus Formeln erzeugt, Umgebungsschatten einrechnet und `web/models.bin`, `web/mesh.js` und `engine/src/mesh.rs` schreibt |
| `web/` | `gl.js` WebGL2-Renderer, `main.js` Eingabe und Oberfläche, `store.js` Speichern, `sound.js` Töne, `sw.js` Offline-Betrieb |
| `entwurf/` | Der erste visuelle Entwurf mit Three.js |

Die Engine schreibt pro Bild alle Instanzen in den WASM-Speicher. Der Renderer lädt diesen Speicher am Stück hoch und braucht pro Modell einen Zeichenaufruf.

## Spielregeln

- Alles wächst von selbst nach. Tiere brauchen kein Futter.
- Kunden warten beliebig lange. Wer schnell bedient wird, gibt Trinkgeld.
- Geld sammelt man selbst ein, bis es einen Kassier gibt.
- Jeder Helfer bekommt ein Beet, einen Stall oder die Mühle zugewiesen und kann geschult werden.
- Die Mühle macht aus 2 Weizen 1 Mehl.
- Bei geschlossenem Spiel steht alles still.

## Spielstand

`store.js` schreibt abwechselnd in zwei IndexedDB-Plätze und zusätzlich nach localStorage. Das Format beginnt mit `GS` und einer Versionsnummer. Bei Änderungen am Format die Version erhöhen und alte Stände in `Game::load` weiter lesen. Die Reihenfolge in `SITES`, `UNLOCKS` und `ITEM` ist Teil des Formats: nur hinten anfügen.
