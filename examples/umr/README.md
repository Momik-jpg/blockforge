# Test in Minecraft (UMR)

`blockforge_test.bf` ist der Zweibeiner aus der Vorlage, dazu die Clips `attack`, `hurt` und `death`, die UMR (`UmrBlockbenchMob`) abspielt.

Getestet am 15.12.2026 in einer eigenen UMR-Arbeitskopie (Branch `test/blockforge-test-mob`). Eingesetzt waren Minecraft 1.20.1, Forge 47.4.16 und GeckoLib 4.8.4 mit dem UMR-Renderer `BlockbenchMobRenderer` und dem QA-Skript `tools/visual_qa/run-blockbench-mob-qa.ps1`.

![Screenshots aus Minecraft](minecraft_qa.png)

**Ergebnis:**
- Kein GeckoLib-Fehler im Log.
- **Textur:** sitzt richtig herum. Das Gesicht ist vorne, die Haare oben, hinten und seitlich.
- **Rechts und links:** Der angreifende rechte Arm ist von vorne gesehen links im Bild, also richtig.
- **Animationen:**
  - `idle` und `walk`: Arme und Beine schwingen gegengleich.
  - `attack`: Der Arm geht nach vorne oben.
  - `hurt`: Der Kopf ruckt zurück.
  - `death`: Der Mob fällt nach hinten und liegt auf dem Boden, ohne darin zu versinken.
