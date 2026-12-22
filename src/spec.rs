//! `blockforge spec`: the whole language and toolbox on one screen, for AI assistants.

pub const TEXT: &str = r#"blockforge – Minecraft/GeckoLib-Modelle als Text (.bf), Blockbench-Ersatz ohne Oberfläche.
Einheiten: Modellpixel (16 = 1 Block), y oben, front = -z, rechte Mob-Seite = +x. # = Kommentar.

.bf SPRACHE
model <name>                      texture <B>x<H> [file bild.png]
bone <n> [parent p] [pivot x y z] [rotate x y z] [color #rrggbb]
cube <n> size w h d (at x y z | from x y z | on <bone.cube> <seite> | above/below <bone.cube>)
     [align <seite>…] [gap g] [rotate x y z] [pivot x y z] [inflate f] [mirror] [uv u v]
     [color #rgb] [face north|south|east|west|up|down u v b h [rot 90]]
rod <n> from x y z to x y z [thick t] [color #]     (ein gedrehter Würfel von A nach B)
sphere <n> at x y z radius r [step s] [color #]     (achteckige Scheiben)
cylinder <n> at x y z radius r height h [axis x|y|z] [color #]
mirror <quelle> -> <ziel>          locator <n> x y z [rot x y z]
paint <bone>[.<cube>] [top bottom front back +x -x sides all] #rgb [glow]
mark <bone.cube> <seite> u v b h #rgb [glow]       style noise .1 edge .3 shade .35 fur .6 density 2
anim <n> length s [loop|once|hold]  key <bone> rot|pos|scale t x y z [ease easeInOutSine]
swing <bone> rot|pos|scale x|y|z amp [phase p] [offset o]   sound t modid:id   event t text
Seiten: top bottom front back +x -x +y -y +z -z

BEFEHLE (Eingabe: .bf, .geo.json, Blockbench .bbmodel (alle Formate) oder Java-Block/Item-.json mit Eltern;
Animation/Textur/Glowmask werden daneben bzw. im assets-Baum gefunden)
build m.bf [--assets res --modid id]   check m [--json] [--profile umr]   info m [--json]
render m [--view front,side|sheet] [--cam yaw,pitch] [--zoom 3 --center x,y,z] [--turntable 8]
         [--unlit] [--ao .6] [--transparent] [--aa 2] [--anim walk --time .3] [--pose bone=x,y,z]
web m [--cam y,p --zoom z --anim clip] | serve m [--lan] | bbmodel m [--format bedrock] (öffnet ohne Plugin) | import m.geo.json | new quadruped wolf
bake-ao m [--strength .5 --reach 2.5]            repack m --density 8      (Per-Face-UV, HD)
paint m --repack 8 --mat "body=scales" --mat "*horn*=horn:#d65a0f" --mat "bauch*@front=plates" [--ao .5]
      Materialien: scales plates horn membrane eye glow claw fur stone wood metal cloth leather flat
merge basis.geo.json teil1.bf teil2.geo.json [--cut x0,y0,z0,x1,y1,z1] -o ordner --name drache
pack m --assets ..\UMR\src\main\resources --modid usless_mobs --id glutdrache   (spielfertig + Prüfung)
gltf m [-o m.glb] | obj m                         (Blender/three.js/Godot, mit Animationen)
compare m bild.png --view side@0,0,512,400 --view front@512,0,512,400 [--tol 2] [--json]
carve front=v.png side=s.png top=o.png --height 32 --cell 1 -o ordner --name x   (aus Bildern schnitzen)
vox modell.vox [--cell 1]                         (MagicaVoxel)
anim mirror|bake|speed|gen|simplify m [--clip walk] [--offset .6] [--fps 20] [--factor 1.5] [--tol .25]   gen: walk idle fly attack roar hurt death
check m --summary   (je Animation eine Zeile: anim-loop = Schleife ruckt, anim-jump = Sprung in einem Bild, anim-clip, anim-gap, anim-ground)
java m [--item] [--assets res --modid id] [--id ns:block/x]   (Vanilla-Block/Item-Modell + Anzeige)
convert ein aus.(geo.json|bbmodel|glb|obj|bf|json|html|png)      (Format aus der Endung)
edit m [--move dx,dy,dz] [--scale .5] [--rename a=b] [--delete bone] [--parent bone=eltern] [--rotate bone=x,y,z] [--ground]
optimize m                                         (verdeckte Würfel/Flächen weg, bewegungssicher)
tex m [--hue 120 --sat 1.2 --bright .9 --tint #88aaff] [--resize 256x256]   (Farbvarianten, Auflösung)
Werkzeug-Ausgabe: -o ordner, --name n, --bf (zusätzlich .bf), --texture bild.png
mcp [--root ordner]   (alle Befehle als MCP-Werkzeuge; werkstatt läuft mit BLOCKFORGE_ROOT = nur dieser Ordner)

ARBEITSWEISE
1. bauen (.bf) -> 2. check -> 3. render --view viewer --unlit und sheet ansehen -> 4. compare gegen Vorlage
5. repack + paint + bake-ao für die Textur -> 6. anim gen/mirror -> 7. optimize -> 8. pack in den Mod, gltf für Blender.
Fremde Modelle: import x.bbmodel (-> .bf zum Weiterschreiben) oder direkt jeden Befehl darauf anwenden.
Alle Ausgaben auf Deutsch; Fehler nennen Zeile und Abhilfe. Exit-Code 1 bei Fehlern.
--mat "*=…" malt um leuchtende Texel herum; Knochen/Würfel ausdrücklich nennen, um sie zu ersetzen.
"#;
