# Meine Gärtnerei

Gärtnerei-Aufbauspiel fürs Tablet im Hochformat. Läuft als PWA komplett offline, der Spielstand bleibt auf dem Gerät.

**Spielen: https://mxzinke.github.io/gaertnerei/**

## Starten

```sh
node build.mjs serve        # baut nach dist/ und startet http://localhost:8080
cargo test --release -p engine
STUNDEN=40 cargo test --release -p engine bot_ -- --nocapture # Testspieler: Tempo und Endlosphase prüfen
cargo run --release -p bake # nur nötig, wenn sich 3D-Modelle ändern
```

Voraussetzung: Rust mit `wasm32-unknown-unknown` und Node. Keine npm-Pakete.

`node build.mjs artefakt` legt zusätzlich `dist-artefakt/` an: die Fassung für ein Claude-Artefakt, ohne Service Worker und damit ohne Offline-Modus.

`node build.mjs pages` testet, baut und veröffentlicht `dist/` als Branch `gh-pages` auf GitHub Pages. Geräte mit installiertem Spiel laden die neue Fassung im Hintergrund, sie gilt ab dem nächsten vollständigen Neustart.

## Aufbau

| Ordner | Inhalt |
| --- | --- |
| `engine/` | Rust, wird zu WASM. `world.rs` feste Daten und Preise, `game.rs` Spielregeln und Spielstand, `render.rs` Kamera, Animation und Instanzen, `lib.rs` Schnittstelle zum Browser |
| `bake/` | Rust-Werkzeug, das alle 3D-Modelle aus Formeln erzeugt, Umgebungsschatten einrechnet und `web/models.bin`, `web/mesh.js` und `engine/src/mesh.rs` schreibt |
| `web/` | `gl.js` WebGL2-Renderer, `main.js` Eingabe und Oberfläche, `store.js` Speichern, `sound.js` Töne, `sw.js` Offline-Betrieb |
| `entwurf/` | Der erste visuelle Entwurf mit Three.js |

Die Engine schreibt pro Bild alle Instanzen in den WASM-Speicher. Der Renderer lädt diesen Speicher am Stück hoch und braucht pro Modell einen Zeichenaufruf.

## Spielregeln

- Pflanzen wachsen von selbst nach. Tiere brauchen Futter: ein Weizen je Ei, zwei Hafer je Milch, ein Hafer je Wolle. Bienen brauchen nichts. Futter kommt auf die Palette vor dem Stall, von Hand, per Band oder durch Helfer.
- Jeder Stall beginnt mit einem Tier, jedes Beet mit einem Drittel seiner Fläche. Weitere Tiere und Beetteile kauft man auf dem Feld daneben (`engine/src/farm.rs`). Ist ein Beet voll, hilft Dünger, 10 % schneller je Stufe, höchstens 20. Mühle, Bäckerei, Konditorei und Kelterei lassen sich ebenso beschleunigen. Beides steht unter „Sorten“.
- Der Korb wächst bis Stufe 41, Sichel und Stiefel bis Stufe 6.
- Kunden warten beliebig lange. Wer schnell bedient wird, gibt Trinkgeld.
- Geld sammelt man selbst ein, bis es einen Kassier gibt.
- Jeder Helfer bekommt ein Beet, einen Stall oder die Mühle zugewiesen und kann geschult werden.
- Mühle: 2 Weizen werden 1 Mehl. Bäckerei: 2 Mehl werden 1 Brot. Konditorei: 2 Mehl, 2 Eier und 1 Milch werden 1 Torte. Zutaten kommen auf die Paletten vor dem Haus, von Hand, per Band oder durch Helfer.
- Helfer sichern nur die Grundversorgung: Sie beliefern Maschinen und Stand, je nachdem, wo etwas fehlt. Aufträge, Gold, Krähen, Huhn sind allein Sache der Spielfigur (`engine/src/fun.rs`).
- Helfer teilen sich auf: Jeder hat seine eigene Pflanze und seinen eigenen Stehplatz vor Ablage, Palette, Kiste und Theke. Was andere schon hintragen, zählt bei der Wahl des Ziels mit. Einmal gewählte Quellen behalten sie, bis dort nichts mehr ist. Wer nichts zu tun hat, wartet an seinem Standort (`engine/tests/gedraenge.rs` misst Zappeln und Ineinanderstehen).
- Am Lieferwagen wählt man einen von bis zu drei Aufträgen. In der Eilzeit zahlt er doppelt, danach normal, eine Strafe gibt es nicht. Aufträge steigern den Ruf: 2 % mehr auf alles je Punkt, ab 50 noch 1 %.
- Der Lieferwagen lässt sich unter „Helfer“ umstellen: selbst beladen, Fahrer oder abbestellt. Der Fahrer holt Ware vom Stand und verkauft sie für 15 % mehr, ohne Eilzeit.
- Der Stand wächst in vier Grössen, danach zu Hofladen, Markthalle und Feinkosthaus (`SHOP_MESH`). Der Laden lässt sich unter „Ausrüstung“ ohne Ende einrichten, 5 % auf alles je Stufe.
- Neben der Futterpalette eines Stalls füllt eine Kiste diese von selbst nach. Wer mit Futter an einer Kiste stehen bleibt, lagert es ein, im Vorbeigehen bleibt es im Korb. Wer ohne Futter kommt, bekommt welches heraus, solange Tiere hungrig sind. Der Helfer eines Stalls füllt die Futterkiste, bei knappem Stand nur bis 30.
- Lagerkisten fassen 30 von jeder Ware, jede Lagerstufe unter „Ausrüstung“ legt 15 dazu, höchstens 20 Stufen. Neben einem Band nehmen sie auf, was am Ziel zu viel wäre, und legen es wieder auf, wenn es dort knapp wird. Ohne Band bringen und holen Helfer und Spielfigur die Ware. Ein Band darf an einer Kiste enden oder beginnen. Dazu 10 % grössere Einkäufe je Kiste. Jede kostet das Doppelte der vorigen, höchstens 20.
- Bänder verstopfen nicht: Die Quelle legt nur auf, was am Ziel noch Platz hat. Beim Einmünden kommt knappe Ware zuerst.
- Der Stand wird unter „Ausrüstung“ an Ort und Stelle zum Hofladen, zur Markthalle und zum Feinkosthaus.
- Ernteschwung: Wer ohne Pause erntet, steigt bis Stufe 4, läuft schneller, reicht weiter und bekommt je Stufe 35 % des Preises sofort dazu.
- Goldpflanzen erntet nur die Spielfigur. Gold und Auftragsware brauchen keinen Korbplatz.
- Krähen fressen reife Beete leer, bis man sie verjagt oder sie nach 14 Sekunden satt sind. Alle fünf bis neun Minuten büxt ein Huhn aus.
- Vogelscheuchen gibt es im Baumodus, sobald das erste zusätzliche Land gekauft ist. Jede erschreckt im Umkreis von 4,5 m acht Krähen, hängt dann 45 Sekunden schief und steht von selbst wieder auf, sofort, wenn die Spielfigur vorbeiläuft. Freche Krähen (mehr mit jedem Rang) ignorieren sie. Geld bringt nur, wer selbst verjagt. Jede weitere kostet das Dreifache, höchstens zehn.
- Der Hof wächst nach hinten und zur Seite: rechts eine Wiese mit Erdbeeren, Schafen und Teich, links ein Weinhang mit Trauben und Kelterei (3 Trauben werden 1 Saft). Beide erreicht man über den Querweg bei `LANE`.
- Drei Ziele laufen immer, sie bringen Sterne. Genug Sterne ergeben einen Rang und die Wahl aus drei dauerhaften Vorteilen.
- Belohnungen richten sich nach dem, was der Stand gerade von selbst einbringt (`Game::sec`), damit Mitspielen in jeder Phase lohnt. `VERGLEICH=1` beim Testspieler misst Mitspielen gegen Zuschauen.
- Jede Sorte lässt sich ohne Ende veredeln: 15 % mehr je Stufe, jede 25. Stufe verdoppelt. Preise und Kosten stehen unten in `world.rs`.
- Ist der Stand für eine Ware voll, kauft er Mitgebrachtes trotzdem, aber nur zum halben Preis. Helfer bringen Überschuss auf den Kompost, das lässt alle Beete ein Stück wachsen.
- Bei geschlossenem Spiel steht alles still.

## Spielstand

`store.js` schreibt abwechselnd in zwei IndexedDB-Plätze und zusätzlich nach localStorage. Dazu kommen frühere Stände (einer je Spieltag, einer vor jedem Neuanfang und jedem Laden), im Menü unter „Frühere Stände“. Ein unlesbarer Stand wird aufbewahrt statt überschrieben, und nur das zuletzt geöffnete Fenster darf speichern.

Safari löscht Daten von Webseiten nach sieben Nutzungstagen ohne Besuch, Spiele auf dem Home-Bildschirm sind davon [ausgenommen](https://webkit.org/tracking-prevention/). Deren Speicher ist von Safari getrennt, der Stand muss also einmal als Datei hinüber. Das Löschen des Symbols oder der Websitedaten übersteht nur die Datei („Sichern“).

Das Format beginnt mit `GS` und einer Versionsnummer (jetzt 4, ältere werden noch gelesen). Bei Änderungen am Format die Version erhöhen und alte Stände in `Game::load` weiter lesen. Die Reihenfolge in `SITES`, `UNLOCKS` und `ITEM` ist Teil des Formats: nur hinten anfügen.

## Schrift

Grandstander, SIL Open Font License 1.1, siehe `web/grandstander-OFL.txt`.
