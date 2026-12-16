# Best Practices: Minecraft-Mob-Modelle und Texturen (Blockbench / GeckoLib, Box-UV)

Stand: 2026-12-16. Ziel: Mod-Mobs auf dem Niveau von Mowzie's Mobs, Alex's Mobs, Minecraft Dungeons/Legends.

**Kennzeichnung der Belege**
- **[Q]** = direkt aus der verlinkten Quelle.
- **[P]** = Praxisregel / eigene Ableitung aus Vanilla-Assets und Pixel-Art-Konventionen, nicht wörtlich belegt. Vor hartem Einsatz in einem Prüftool am Projekt verifizieren.
- **[V]** = Vanilla-Werte aus dem Gedächtnis (Modellklassen `FoxModel`, `WolfModel`). Mit `minecraft-dev` / Vanilla-PNG gegenprüfen.

Wichtigste Quellen:
- Blockbench Minecraft Style Guide: https://www.blockbench.net/wiki/guides/minecraft-style-guide
- Bedrock Wiki, Modeling: https://wiki.bedrock.dev/visuals/bedrock-modeling
- Faithful f32 Texturing Guidelines: https://docs.faithfulpack.net/pages/textures/f32-texturing-guidelines
- Faithful Glossar: https://docs.faithfulpack.net/pages/textures/glossary
- Slynyrd Pixelblog 1, Color Palettes: https://www.slynyrd.com/blog/2018/1/10/pixelblog-1-color-palettes
- GeckoLib Emissive / AutoGlowingGeoLayer: https://github.com/bernie-g/geckolib/wiki/Emissive-Textures-(Geckolib3), https://modrinth.com/mod/geckolib/version/5.1.0, https://mcreator.net/node/116514
- Mojang Maker Series (Goblin Chef, Peter Sheff): https://learn.microsoft.com/en-us/minecraft/creator/documents/makerseriesmakingthegoblinchef

Nicht gefunden (frei zugänglich): Interviews/Devlogs von BobMowzie oder dem Alex's-Mobs-Autor zu Modellierregeln, Jappa-Text zur Mob-Lesbarkeit. Aussagen zu deren Stil sind daher **[P]** (Beobachtung der Mods).

---

## 0. Grundmassstab

- 1 Block = 16×16×16 px = 1 m³; 1 px ≈ 6,25 cm; 1 px = 1 Einheit in Blockbench. [Q] Blockbench Style Guide
- Standarddichte 16 px pro Block, d. h. **1 Texel pro Modelleinheit**. Höhere Dichte nur bei sehr grossen Modellen. [Q] https://www.planetminecraft.com/group/texturing_101/ bzw. Bedrock-Guide-Zusammenfassung
- UV-Pixelverhältnis überall gleich halten, keine gestauchten/gestreckten Texturen. [Q] Blockbench Style Guide
- **Mixels** (Pixel unterschiedlicher Auflösung in einem Asset, z. B. 1×1 neben 2×2) sind ein Qualitätsfehler. Auf Modellen: Elemente < 1 Einheit oder stark aufgeblasene Elemente. Leicht aufgeblasene Elemente sind akzeptiert. [Q] Blockbench Style Guide, Faithful Glossar
- Jeder Würfel mindestens 1 Einheit in jeder Richtung, sonst wird die Box-UV 0 px breit (Grössen werden für UV abgerundet). [Q] Bedrock Wiki
- Erst modellieren, dann malen: Form muss weitgehend fix sein, sonst Neumalen. [Q] https://learn.microsoft.com/en-us/minecraft/creator/documents/blockbench

---

## 1. Augen auf kleinen Pixelgesichtern

### 1.1 Grösse und Aufbau
- Vanilla-Augen sind 1–2 Texel gross; Baby-Mobs haben nur 1 Texel pro Auge (Ressourcenpacks ergänzen gezielt einen zweiten). [Q] https://www.curseforge.com/minecraft/texture-packs/double-pixel-eyes
- Vanilla-Fuchsaugen gelten in der Community als „derp“, weil sie zu breit/rund wirken (ein Packautor nennt „3 Pixel breit“). Der Fix „Eye of the Fox“ ändert nur ~2 Pixel und macht die Augen schmal und „raubtierhaft wie beim Wolf statt wie beim Schwein“. → Kleine Pixeländerungen am Auge haben grosse Wirkung auf den Charakter. [Q] https://mcpedl.com/eye-of-the-fox/, https://modrinth.com/resourcepack/smart-foxes
- **Regel [P]:** Bei 16-px-Dichte und Kopf 6–8 Texel breit: Auge = **2 Texel breit × 1 Texel hoch** (Raubtier, wach) oder **2×2** (niedlich/gross). Nie grösser als ca. 1/4 der Gesichtsbreite pro Auge, sonst „Brille/Goggles“.
- **Aufbau 2×1 [P]:** 1 heller Sklera-/Iris-Texel aussen + 1 dunkler Pupillen-Texel innen (zur Nase hin) → Blick wirkt fokussiert nach vorn. Pupille aussen = schielend/dumm.
- **Aufbau 2×2 [P]:** oben-innen dunkle Pupille, unten Iris-Farbe (gesättigt), ein Glanzlicht nur wenn ≥ 3×3 möglich. Bei 2×2 kein reinweisses Glanzlicht, das frisst die Pupille.
- **Glanzlicht [P]:** 1 Texel, nicht reinweiss (#FFFFFF), sondern helle Warmtöne; beide Augen auf **derselben Seite** (konsistente Lichtquelle oben-links/oben-vorn). Asymmetrische Glanzlichter = schielender Eindruck.
- **Kein Rundum-Outline [P]:** Ein dunkler 1-Texel-Ring um ein 2×2-Auge ergibt sofort den Goggles-Look. Stattdessen nur **oberes Lid/Brauen-Texel** (1 dunkler Texel darüber, = Schatten unter dem Brauenwulst) und darunter eine leicht hellere Wangenfarbe. Mojang-Artist legt Schatten explizit „unter die Augenbraue“. [Q] Goblin Chef Tutorial
- **Augen-Kontrast [P]:** Pupille ist der dunkelste oder zweitdunkelste Wert im ganzen Gesicht; Augenumfeld (Maske/Fell) mindestens 2 Rampenstufen davon entfernt, sonst verschwindet das Auge auf Distanz.
- **Squares vermeiden [P]:** Reine Quadrate wirken mechanisch. Abhilfe: 2×1 statt 2×2, oder 2×2 mit einem Eck-Texel in Fellfarbe (Mandel-/Schrägform), Augen leicht schräg (inneres Texel 1 tiefer als äusseres bei Raubtieren).
- **Abstand [P]:** Mindestens 1, besser 2 Texel zwischen den Augen bei kleinen Schnauzentieren; bei Kopf 8 breit typischerweise Augen an x=1–2 und x=5–6 (0-basiert), d. h. 2 Texel Steg.

### 1.2 Gemalt vs. eigener Würfel
- Standard (Vanilla, Alex's Mobs) [P]: **Augen gemalt** auf der Kopf-Frontfläche. Eigene Augen-Würfel nur für Animation (Blinzeln, Pupillen), dann als 0-tiefe Plane oder Würfel mit Inflate 0.01 knapp vor der Fläche (Z-Fighting vermeiden, siehe 3.4).
- Kleine Teile lieber als **Planes (2-Flächen-Elemente) + transparente Pixel** als viele Mini-Würfel. [Q] Blockbench Style Guide
- Blinzeln [P]: separate Lid-Plane (gleiche Fellfarbe) die per Scale/Visibility eingeblendet wird, oder Texturwechsel; nicht das Auge selbst skalieren (Mixel).

### 1.3 Vanilla-Referenzen [V/P, verifizieren]
- Wolf: schmale 2×1-Augen, dunkle Pupille + heller Texel, darüber dunkle Brauen-Texel → „Raubtier, wach“.
- Fuchs: breitere Augen, gilt als „derp“ (s. o.).
- Katze/Ozelot: farbige Iris (grün/gelb) + dunkler Schlitz-Texel → Gattung über Irisfarbe lesbar.
- Spinne/Enderman: Augen leuchten über eigene Emissive-Textur (Vanilla `RenderType.eyes`). [Q] GeckoLib-Wiki
- Alex's Mobs [P, Beobachtung]: konsequent 1–2-Texel-Augen, Pupille innen, starke Maske/Fellzeichnung um das Auge statt Outline.

### 1.4 Leuchtende Augen (Emissive)
- GeckoLib 4/5: Kopie der Basistextur als `<name>_glowmask.png` (gleiche Abmessungen), alles nicht Leuchtende löschen, im Renderer `addRenderLayer(new AutoGlowingGeoLayer<>(this))`. [Q] https://mcreator.net/node/116514
- Ab GeckoLib 5.0-alpha2 entfernt der Layer keine Bereiche der Basistextur mehr; Glowmask-Bild statt `.mcmeta`. 5.1.0: `getBrightness`, `shouldAddZOffset`, `shouldRespectWorldLighting`. [Q] https://modrinth.com/mod/geckolib/version/5.1.0, https://modrinth.com/mod/geckolib/version/5.0-alpha2
- GeckoLib 3 nutzte `LayerGlowingAreasGeo` mit `RenderType::eyes` analog Spinnenaugen. [Q] GeckoLib-Wiki
- **Regeln [P]:** Nur 1–4 Texel pro Auge in die Glowmask; Leuchtfarbe hell + gesättigt, auf Basistextur denselben Texel bereits hell malen (sonst tagsüber stumpf). Keine Glow-Halos auf Nachbartexeln (wirkt wie Mixel-Unschärfe). Hue-Shift **nicht** auf Lichtquellen anwenden. [Q-Teil] PixelJoint-Hinweis via https://pixeljoint.com/forum/forum_posts.asp?TID=15138

---

## 2. Texturen

### 2.1 Palette und Hue-Shifting
- Rampe vom Mittelton aus bauen: erst 1 Schatten + 1 Licht, grob schattieren, dann weitere Stufen. Schrittweiten zwischen Stufen gleichmässig halten. Bewusst eingeschränkte Palette. [Q] Blockbench Style Guide
- Gerade Rampen (nur Helligkeit) wirken dumpf; hue-geshiftete Rampen bevorzugt. [Q] Blockbench Style Guide; Beginner-Fehler laut https://schoolrp.net/posts/305106
- Slynyrd: 9 Swatches/Rampe, **+20° Hue pro Stufe** als Obergrenze („20 is about as high as I go“), Richtung: heller = wärmer (Richtung Gelb), dunkler = kühler (Richtung Blau/Violett). Mittelstufe = gesättigtste Farbe. Sättigung peakt in der Mitte, nie 0 % oder 100 %; Helligkeitsschritte werden gegen 100 % kleiner; helle Töne entsättigen, dunkle eher gesättigter. [Q] Slynyrd
- Generator-Richtwert: 15–25° Shift pro Stufe, Schatten → Blau, Licht → Gelb. [Q] https://ziva.sh/tools/pixel-art-palette-generator
- Faithful: Palette **≤ ~10 Farben** pro Textur; neue Farben nur 1–2 für Übergänge; dunkelste und hellste Farbe **nie direkt nebeneinander** (immer eine Übergangsstufe). [Q] Faithful f32
- **Konkret für Mob-Fell [P]:** pro Material 4–5 Stufen (z. B. Fuchsorange: tiefster Schatten Hue −15…−25° Richtung Rotviolett, Sättigung +5–10; Licht Hue +10…+15° Richtung Gelb, Sättigung −10–15). Gesamt-Mob 12–20 Farben (Fell 5, Bauch/Weiss 3–4, Maske/Pfoten dunkel 3, Augen 2–3, Nase/Innenohr 2).
- **Werte-Kontrast [P]:** Zwischen benachbarten Rampenstufen ≥ 8–12 % Value-Differenz (HSV-V), sonst Banding-Gefühl ohne Lesbarkeit. Gesamtumfang einer Rampe ~40–60 % V. Graustufen-Test: Die Silhouetten-Zonen (Rücken, Bauch, Maske) müssen in S/W unterscheidbar bleiben.
- Weiss/Schwarz [P]: kein reines #FFFFFF / #000000 im Fell; Weiss leicht warm (Licht) bzw. bläulich-violett im Schatten, Schwarz als dunkles Braun/Violett.

### 2.2 Schattierungsfehler vermeiden
- Kein **Noise** (bringt keine Information, macht Textur unlesbar). Keine **Pillow-Shading** (konzentrisch), kein **Pancake-Shading** (Licht/Schatten gegenüber ohne Formbezug), kein **Banding** (fette Linien, Treppen-Banding, Ecken-Hugging), keine Jaggies. Werkzeuge ohne Glättung (Pencil, Fill, Eraser). Dithering sparsam und konsistent. [Q] Blockbench Style Guide
- Einzelne isolierte Pixel im Dithering vermeiden (Pixel ohne gleichfarbigen Nachbarn). Banding-Streifen auf 1–2 px verengen. Kaum sichtbares Noise entfernen. [Q] Faithful f32
- Licht kommt global von **oben-links/oben-vorn**. [Q] (Items) Blockbench Style Guide
- **Entity-Regel:** Oben und vorne heller als unten und hinten; die Oberseite **deutlich** heller als die Unterseite. [Q] Blockbench Style Guide
- Ablauf Entity: Template generieren → Farbverteilung mit 1 Schatten + 1 Licht skizzieren → Stufen ergänzen → Material definieren → Banding entfernen. [Q] Blockbench Style Guide

### 2.3 Fell richtungsgebunden malen
- Fell, Haar, Wolle: **lineares Dithering, das sichtbare Strähnen bildet**; reguläres Dithering und Anti-Aliasing nur ergänzend. Haut/Leder: vor allem Anti-Aliasing, plastischen Look und starkes Banding vermeiden. [Q] Faithful f32
- **Strichrichtung [P]:**
  - Seitenflächen Körper: Strähnen laufen **von vorn nach hinten und leicht schräg nach unten** (Kopf → Schwanz). In Box-UV liegt die Körperlänge je nach Rotation in V- oder U-Richtung: Richtung pro Fläche prüfen, nicht global malen.
  - Oberseite (Rücken): Strähnen längs der Wirbelsäule, von Kopf zu Schwanz; Spitzen-Texel (hell) zeigen nach hinten.
  - Beine: vertikal nach unten; unterste 1–2 Texel = Pfote in Abzeichenfarbe.
  - Schwanz: Längssträhnen zur Spitze, Spitze in Abzeichenfarbe (Fuchs: weiss, 2–3 Texel).
  - Kopf: Strähnen vom Nasenrücken radial nach hinten/aussen; Wangen-Fell als 1–2-Texel-Zacken an der Unterkante der Seitenfläche.
- **Strähnen-Bau [P]:** Strähne = 2–4 Texel lang, 1 Texel breit; Abfolge dunkel (Wurzel/Spalt) → Mittelton → Licht (Spitze). Cluster in Gruppen von 3–5 Strähnen, nicht gleichmässig verteilt (sonst Noise/Muster). Max. ~30 % der Fläche mit Strähnen-Detail, Rest ruhiger Mittelton.
- **Kantenbruch [P]:** An der Silhouette (Unterkante Bauch, Rückenkante, Wangen) 1-Texel-Zacken in der Nachbarfarbe → bricht die harte Würfelkante, Fell wirkt weicher. Sparsam, alle 2–4 Texel ein Zacken.

### 2.4 Kanten, AO, Würfelübergänge
- **Kantenlicht [P]:** obere Kante der Seitenflächen (1 Texel) eine Stufe heller, wo sie an die Oberseite grenzt; untere Kante eine Stufe dunkler (Bodenschatten-/AO-Gefühl). Nicht auf allen vier Kanten (= Pillow-Shading).
- **Kontakt-AO [P]:** Wo Kopf auf Hals/Brust, Beine am Rumpf und Schwanz am Becken sitzen: 1–2 Texel dunklere Zone auf dem Elternteil rund um die Ansatzstelle, und die ersten 1–2 Texel des Kindteils ebenfalls abgedunkelt → versteckt Fugen bei Rotation.
- Zylindrische Teile (Beine, Schwanz): beide Seiten schattieren, Licht nahe der Mitte. [Q] Faithful f32

### 2.5 Draufsicht lesbar machen
- Grundregel [Q]: Oberseite deutlich heller als Unterseite (Blockbench Style Guide). Spieler sehen Mobs überwiegend von oben-schräg [P].
- **Top-View-Regeln [P]:**
  - Rücken trägt die Hauptzeichnung: Sattel/Rückenfleck, Aalstrich (Spine-Stripe 1–2 Texel breit, eine Stufe dunkler, mittig, läuft über Kopf → Hals → Rücken → Schwanz durchgehend und über Würfelgrenzen hinweg ausgerichtet).
  - Ohrrücken (Hinterseite der Ohren) dunkel/schwarz (Fuchs: schwarze Ohrrückseiten) → Ohren lesen sich von oben und hinten.
  - Kopf-Oberseite: Stirnzeichnung oder Maske, die in die Schnauzen-Oberseite übergeht; Schnauze oben eine Stufe heller als Kopf-Seiten.
  - Bauch/Unterseite und Innenseiten Beine heller/weisser (Countershading), aber Unterseite insgesamt dunkler als Rücken (Licht von oben).
  - Pfoten von oben: 1 Texel dunkle Zehenlinie auf der Oberseite der Beinwürfel.
  - Prüfen: Screenshot von oben bei ~64 px Darstellungsgrösse. Spezies und Laufrichtung müssen erkennbar sein.

### 2.6 Vanilla-Tiere als Referenz [V/P]
- Fuchs: Rumpf orange mit weissem Bauch, weisse Schnauze/Wangen, schwarze Pfoten und Ohrrücken, weisse Schwanzspitze. Starke Farbblöcke statt Strähnen-Detail; Detail fast nur über Zonen und wenige Fell-Texel.
- Wolf: grau-weiss, dunklere Rückenpartie und Mähne (eigener grösserer Würfel), Schnauze heller. Wenige Farben, klare Zonen.
- Lehre [P]: Vanilla-Niveau = klare Farbzonen + 3–4 Stufen. Mod-Niveau (Alex's Mobs) = dieselben Zonen + richtungsgebundene Strähnen + Hue-Shift + Kontakt-AO, aber immer noch ohne Noise.

---

## 3. Modellieren

### 3.1 Silhouette und Proportionen
- Proportionen steuern die Lesart: grosser Kopf = niedlich, übertriebener Torso/Arme = stark. [Q] Blockbench Style Guide
- Elementanzahl so gering wie möglich, aber nicht unkenntlich vereinfachen. Kleine Objekte dürfen unmassstäblich sein, damit sie lesbar bleiben. [Q] Blockbench Style Guide
- Schrägen/Kurven nicht als Treppenstufen aus Würfeln, sondern ein rotiertes Element; nebeneinander rotierte Elemente als Kurve sind unerwünscht. Kugeln/Zylinder als ein Element. [Q] Blockbench Style Guide
- **Vanilla-Masse kleiner Vierbeiner [V, verifizieren]:**
  - Fuchs: Kopf 8×6×6, Schnauze 4×2×3, Ohren 2×2×1, Rumpf 6×11×6, Beine 2×6×2, Schwanz 4×9×5.
  - Wolf: Kopf 6×6×4, Schnauze 3×3×4, Ohren 2×2×1, Rumpf 6×9×6, Mähne 8×6×7, Beine 2×8×2, Schwanz 2×8×2.
- **Proportionsregeln [P]:** Kopfbreite ≥ Rumpfbreite (oder +2) für Charme; Schnauze 40–60 % der Kopfbreite, 2–4 tief; Beinlänge ≈ Rumpfhöhe (Fuchs 6/6). Die Silhouette muss in allen vier Ansichten (vorne, seitlich, oben, 3/4) eine erkennbare Gattung zeigen: Ohren + Schnauze + Schwanz sind die drei Schlüssel-Silhouettenmerkmale.

### 3.2 Würfelzahl [P]
- Vanilla-Vierbeiner: 8–12 Würfel. Hochwertige Mod-Mobs (Alex's Mobs/Mowzie's): ca. 15–40 für kleine/mittlere Tiere, Bosse 60–150. Jeder Würfel muss Silhouette oder Animation dienen. Dekor-Detail gehört in die Textur.

### 3.3 Gelenke, Pivots, Lücken
- Pivots an die beweglichen Gelenke setzen, Würfel gruppieren (sonst keine Bones im Animator). [Q] Goblin Chef Tutorial
- **Regeln [P]:**
  - Pivot **in der Gelenkmitte** = Mitte der Überlappungszone, nicht an der Würfelkante. Bein-Pivot: oberes Ende des Beins, 1 Texel innerhalb des Rumpfs.
  - Kindwürfel **1–2 Einheiten in den Elternwürfel hineinragen lassen** (Bein in Rumpf, Hals in Kopf, Schwanzansatz ins Becken). Dann entsteht bei ±30–45° Rotation keine sichtbare Lücke.
  - Maximale Rotationswinkel testen (Walk ±35°, Sitz/Sprung bis 90°) und in jeder Extremposition aus 6 Ansichten auf Spalt prüfen.
  - Kontakt-AO in der Textur (2.4) kaschiert Restkanten.
- **Schwanz aus Segmenten [P]:** 2–4 Segmente, jedes ein Bone mit Pivot an seinem Anfang, jedes Segment 1 Einheit in das vorherige hineinragend, nach hinten je 0–1 Einheit schmaler oder mit Inflate −0.25 bis −0.5 (Achtung Mixel-Regel: nur leicht). Spitze als eigenes Segment in Abzeichenfarbe. Animation mit Phasenversatz pro Segment (Overlap). Buschiger Schwanz: mittleres Segment am breitesten.
- **Köpfe [P]:** Schnauze als eigener Würfel, 1 Einheit in den Kopf versenkt; Nasenspitze (1×1 dunkler Texel oder 2×1) auf der Front und Oberkante. Von oben muss die Schnauze schmaler als der Kopf sein (Keilform), von der Seite tiefer angesetzt als die Augenlinie. Ohren 1 Einheit tief, leicht nach aussen rotiert (10–20°), Pivot an der Ohrbasis.

### 3.4 Z-Fighting und Inflate
- Teilen zwei Elemente eine Flächenposition, eines um **0.01 oder −0.01** inflaten, je nach gewünschter Priorität. [Q] Bedrock Wiki
- Alternative Community-Werte: ~0.001; Gegenmeinung: Inflate kann auf Bedrock falsch rendern und bei ungeraden Werten UVs verzerren → stattdessen einen Würfel minimal schrumpfen. [Q] r/Blockbench-Thread https://axebps-redlib.hf.space/r/Blockbench/comments/1ifwvvw/how_to_prevent_z_fighting
- Kleinere Details: Element pro Richtung um 1 vergrössern und Inflate −1 → erzeugt kleinere Pixel, Mixel-Gefahr. [Q] Bedrock Wiki
- Halbtransparente Elemente ans Ende der Elementliste, sonst rendern sie nicht dahinter. [Q] Bedrock Wiki
- **Regeln [P]:** Inflate-Betrag |x| ≤ 0.5 für sichtbare Hüllen (Fellkragen, Mähne), sonst Mixel; für Z-Fight-Fix 0.01. Keine zwei Würfel mit koplanaren, gleich grossen, sichtbaren Flächen.

### 3.5 Box-UV-spezifisch
- In Box-UV ist **north = vorne** (Gesicht). [Q] Blockbench Style Guide
- Box-UV erzwingt konstante Dichte, solange keine Scale-Transformationen auf Würfeln liegen [P]. Rotierte Teile (z. B. Fuchs-Rumpf 90° gekippt) drehen die Fellrichtung in der UV → Strichrichtung pro Fläche planen (2.3).

---

## 4. Prüfliste (automatisierbar = [A], Sichtprüfung = [S])

1. [A] Alle Würfel ≥ 1 Einheit pro Achse (Ausnahme: bewusste Planes mit Tiefe 0). [Q] Bedrock Wiki
2. [A] Texel-Dichte einheitlich: UV-Grösse pro Fläche = Würfelgrösse × (Texturbreite/UV-Breite); Abweichung > 0 → Mixel-Warnung. Keine Scale-Werte ≠ 1 auf Würfeln.
3. [A] Inflate: |inflate| ≤ 0.5; Werte zwischen 0 und 0.01 nur als Z-Fight-Fix markiert.
4. [A] Koplanare überlappende sichtbare Flächen zwischen Würfeln (gleiche Ebene, Flächenüberlappung > 0) → Z-Fighting-Fehler.
5. [A] Jeder animierte Bone hat Pivot innerhalb oder auf der Oberfläche seines Elternwürfels; Kindwürfel überlappt Elternwürfel um ≥ 1 Einheit an der Gelenkseite.
6. [A] Lücken-Test: alle Animationen bei Extremkeyframes samplen, Abstand zwischen Kind- und Elternvolumen muss ≤ 0 sein (Überlappung).
7. [A] Palette: Farbanzahl pro Textur (ohne Alpha) zählen; Warnung > 32, Ziel 12–24 bei 64×64. Keine reinen #000000 / #FFFFFF im Fell.
8. [A] Hue-Shift-Check: Für jede erkannte Rampe (Cluster ähnlicher Hue) muss der Hue mit steigender Helligkeit Richtung Gelb (≈ 60°) wandern und mit fallender Helligkeit Richtung Blau/Violett (≈ 240–270°); 5–25° pro Stufe.
9. [A] Noise-Check: Anteil isolierter Pixel (keine gleichfarbigen 4-Nachbarn) auf einer Fläche < ~5 %.
10. [A] Extrem-Nachbarn: dunkelste und hellste Farbe dürfen nicht 4-benachbart sein (ausser Pupille/Glanzlicht). [Q] Faithful f32
11. [A] Oberseite heller als Unterseite: mittlere Luminanz Top-Faces > Bottom-Faces (Richtwert ≥ 15 %), Front ≥ Back. [Q] Blockbench Style Guide
12. [A] Augen: genau 2 Augen-Cluster auf der Kopf-Front (north), je ≤ 2×2 Texel bei Kopf ≤ 8 breit, symmetrisch, Pupillen-Texel ist dunkelster Wert des Gesichts; kein geschlossener dunkler Ring um das Auge (Goggles-Check).
13. [A] Glowmask: gleiche Abmessungen wie Basistextur, nur Texel, die auch in der Basis hell sind; Anteil leuchtender Texel klein (< 2 % der Textur). [Q-Teil] GeckoLib/MCreator
14. [A] Elementreihenfolge: halbtransparente Elemente am Ende. [Q] Bedrock Wiki
15. [S] Silhouette in 4 Ansichten (vorne, Seite, oben, 3/4) als schwarze Fläche: Gattung erkennbar.
16. [S] Draufsicht bei kleiner Grösse: Rückenzeichnung, Ohrrücken, Schwanzspitze lesbar.
17. [S] Fellrichtung pro Fläche folgt Körperfluss (Kopf → Schwanz, Beine nach unten), auch auf rotierten Teilen.
18. [S] Graustufen-Test: Farbzonen unterscheidbar, Augen sichtbar.
19. [S] Kein Pillow-, Pancake-Shading, kein Banding, keine Treppen-Kurven aus Würfeln. [Q] Blockbench Style Guide
20. [S] Ingame-Test bei Tag, Nacht, unter Wasser; Glow nur nachts dominant.
