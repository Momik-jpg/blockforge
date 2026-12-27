//! `blockforge spec`: a short core text and one chapter per topic, for AI assistants. Reading only
//! what the job needs saves most of the tokens.

/// (name, what it is for, text)
pub const TOPICS: &[(&str, &str, &str)] = &[
    ("modell", ".bf-Sprache: Kreaturen, Items, Blöcke", MODELL),
    ("werkstatt", "alle Befehle für Modelle, Texturen, Animationen, Export", WERKSTATT),
    ("bau", ".bau-Sprache: Bauwerke, Strukturen, Weltgenerierung", BAU),
    ("terrain", "Landschaften als Blöcke oder Höhenbild", TERRAIN),
    ("schleifen", "let, repeat, if, part, use, include, {Formeln} für .bf und .bau", SCHLEIFEN),
    ("addon", "Projektregeln, Farben, Bauteile, Rezepte", ADDON),
    ("netz", "Sculta/Bob/Blender-Netze in Würfel oder Blöcke umwandeln", NETZ),
];

pub const CORE: &str = r##"blockforge: Minecraft-Modelle (.bf), Bauwerke und Landschaften (.bau) als Text, ohne Oberfläche.
Einheiten .bf: Pixel (16 = 1 Block), y oben, front = -z, rechte Mob-Seite = +x. .bau: Blöcke, y 0 = Boden, Norden = -z.
WAS WILLST DU BAUEN?                 KAPITEL (blockforge spec <kapitel>)
Kreatur, Item, Blockmodell           modell, dann werkstatt
Haus, Turm, Ruine, Dungeon           bau
Landschaft, Insel, Höhle, Höhenbild  terrain
Skulptur aus Sculta/Bob/Blender      netz
ABLAUF (immer gleich): schreiben -> check -> render ansehen -> verbessern -> bauen.
  blockforge new quadruped wolf | check wolf.bf | render wolf.bf --view sheet -o wolf1.png | build wolf.bf
  blockforge new turm burg      | bau check burg.bau | bau render burg.bau -o b1.png | bau build burg.bau -o burg.nbt
Mehrere Schritte in einem Aufruf: batch -c "check w.bf --summary" -c "render w.bf -o w2.png"  (bricht beim ersten Fehler ab)
Projektregeln und fertige Teile: addon list, addon info <name>, addon run <name>/<rezept> in=datei
Fehler nennen Zeile und Abhilfe. Exit-Code 1 = Prüfung nicht bestanden, 2 = Fehler. Je Bild ein neuer Dateiname.
"##;

const MODELL: &str = r##".bf SPRACHE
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
Beispiel:
model wolf
texture 64x64
bone body pivot 0 10 0
cube torso size 7 6 12 at 0 7 0 color #8a8f98
bone head parent body pivot 0 11 -6
cube skull size 6 6 5 at 0 9.5 -8 color #9aa0a8
mark head.skull front 1 2 1 1 #202020
bone right_leg parent body pivot 2 7 4
cube l size 2 7 2 at 2 0 4 color #777c85
mirror right_leg -> left_leg
anim walk length 1 loop
swing right_leg rot x 30
Regeln: wenige grosse Blöcke; Kindwürfel ragen 1 px in den Eltern-Würfel; Pivot am Gelenk; ruhige Farben (noise bis .1).
"##;

const WERKSTATT: &str = r##"BEFEHLE (Eingabe: .bf, .geo.json, Blockbench .bbmodel (alle Formate) oder Java-Block/Item-.json mit Eltern;
Animation/Textur/Glowmask werden daneben bzw. im assets-Baum gefunden)
build m.bf [--assets res --modid id]   check m [--json] [--profile umr]   info m [--json]
render m [--view front,side|sheet] [--cam yaw,pitch] [--zoom 3 --center x,y,z] [--turntable 8]
         [--unlit] [--ao .6] [--transparent] [--aa 2] [--anim walk --time .3] [--pose bone=x,y,z]
web m [--cam y,p --zoom z --anim clip] | serve m [--lan] | bbmodel m [--format bedrock] (öffnet ohne Plugin) | import m.geo.json | new quadruped wolf
bake-ao m [--strength .5 --reach 2.5]            repack m --density 8      (Per-Face-UV, HD)
paint m --repack 8 --mat "body=scales" --mat "*horn*=horn:#d65a0f" --mat "bauch*@front=plates" [--ao .5]
      Relief mit Licht (--repack 8..12): steel gold bronze hide pelt timber rock ashlar velvet crystal bone mail jelly
        dazu :glatt :rand :lamellen :gravur, :rand#d9a441 (zweite Farbe am Rand), z. B. --mat "*brust*=steel:gravur:rand#d9a441"
      Einfach: scales plates horn membrane eye glow claw fur stone wood metal cloth leather flat
merge basis.geo.json teil1.bf teil2.geo.json [--cut x0,y0,z0,x1,y1,z1] -o ordner --name drache
pack m --assets ..\UMR\src\main\resources --modid usless_mobs --id glutdrache   (spielfertig + Prüfung)
gltf m [-o m.glb] | obj m                         (Blender/three.js/Godot, mit Animationen)
compare m bild.png --view side@0,0,512,400 --view front@512,0,512,400 [--tol 2] [--json]
carve front=v.png side=s.png top=o.png --height 32 --cell 1 -o ordner --name x   (aus Bildern schnitzen)
vox modell.vox [--cell 1]                         (MagicaVoxel)
anim mirror|bake|speed|gen|simplify|ground m [--clip walk] [--offset .6] [--fps 20] [--factor 1.5] [--tol .25]   gen: walk idle fly attack roar hurt death
anim walk m [--length 1 --amp 1]   (Gang mit Füssen, die fest am Boden stehen, Knie werden berechnet; nennt das passende Tempo im Spiel)
Rüstung/Krone: new ruestung|krone x, Form ändern, dann addon run minecraft/ruestung in=x.bf name=x out=fertig (malen, Bild, ohne Figur ausliefern)
      ground = Füsse aus dem Boden heben (--body: ganzes Tier)
check m --summary   (je Animation eine Zeile: anim-loop = Schleife ruckt, anim-jump = Sprung in einem Bild, anim-clip, anim-gap, anim-ground)
java m [--item] [--assets res --modid id] [--id ns:block/x]   (Vanilla-Block/Item-Modell + Anzeige)
convert ein aus.(geo.json|bbmodel|glb|obj|bf|json|html|png)      (Format aus der Endung)
edit m [--move dx,dy,dz] [--scale .5] [--rename a=b] [--delete bone] [--parent bone=eltern] [--rotate bone=x,y,z] [--ground]
optimize m                                         (verdeckte Würfel/Flächen weg, bewegungssicher)
tex m [--hue 120 --sat 1.2 --bright .9 --tint "#88aaff"] [--resize 256x256] [--colors 24] [--list]
tex m --ramp "#dunkel,#mittel,#hell" [--near "#rrggbb" --range 60]   (Farben nach Helligkeit neu: Eis-, Glut-, Goldvariante)
check m --slits        (Spalten, durch die man hindurchsieht)      check m --profile <addon>/<profil>
hitbox m [--boxes 6]   (sized(b, h), Augenhöhe, Reichweite je Angriff, VoxelShape)
icon m --size 32 [--cam -35,25] [--colors 16]            (Inventarsymbol)
sprite schwert.png --length 32 --thick .8 [--bf]         (gezeichnetes Item als flaches 3D-Modell)
Werkzeug-Ausgabe: -o ordner, --name n, --bf (zusätzlich .bf), --texture bild.png
mcp [--root ordner]   (alle Befehle als MCP-Werkzeuge; werkstatt läuft mit BLOCKFORGE_ROOT = nur dieser Ordner)

ARBEITSWEISE
1. bauen (.bf) -> 2. check -> 3. render --view viewer --unlit und sheet ansehen -> 4. compare gegen Vorlage
5. paint --repack 10 mit Relief-Materialien für die Textur -> 6. anim walk, gen, mirror -> 7. optimize -> 8. pack in den Mod, gltf für Blender.
Fremde Modelle: import x.bbmodel (-> .bf zum Weiterschreiben) oder direkt jeden Befehl darauf anwenden.
Alle Ausgaben auf Deutsch; Fehler nennen Zeile und Abhilfe. Exit-Code 1 bei Fehlern.
--mat "*=…" malt um leuchtende Texel herum; Knochen/Würfel ausdrücklich nennen, um sie zu ersetzen.
"##;

const BAU: &str = r##".bau SPRACHE (Blöcke, y 0 = Oberkante des Baugrunds, eine Form je Zeile; Kapitel schleifen gilt auch hier)
plan <name> size B H T [ground n] [seed n]          ground = Schichten unter y 0 (Keller)
block <name> = <mischung>                           eigener Name: block mauer = stone_bricks*7|andesite*2
Mischung: a*5|b (ruhige Flecken)  ~a*5|b (je Block zufällig)  a|- (- = Lücke lassen)  Zustände: oak_log[axis=x]
Höhe y: Zahl, ~ (auf dem Gelände) oder ~3 (3 darüber). only air|solid|<block> = nur dort setzen
put x y z <m>            box x y z x y z <m> [hollow [n]|walls|frame|corners] [only …]      clear/void x y z x y z
cylinder x y z radius r [rz] height h <m> [hollow n] [axis x|y|z]     cone … radius r height h     sphere x y z radius r [rv]
        above y / below y = nur ab bzw. bis zu dieser Höhe (Kuppel: sphere … above y); rz, rv = zweiter Radius
line x y z x y z <m> [thick n]
roof x0 y z0 x1 z1 <holz, z. B. dark_oak> [axis x|z] [over n] [gable <m>] [trim <holz>] [hip]
stairs x y z <richtung nach oben> <block> [count n] [width n] [fill <m>]      door x y z <richtung> oak_door [right]
tree x y z oak|birch|spruce|pine|jungle|acacia|dark_oak|cherry|dead [höhe]
scatter x0 z0 x1 z1 <m>|tree <art> [density .1] [on grass_block] [slope 2] [gap 4]
copy x y z x y z to x y z [rotate 90] [mirror x|z]        paste datei.nbt|.bau|.schem at x y z [rotate 90]
replace <a> with <m> [in x y z x y z]     loot x y z chests/simple_dungeon     nbt x y z {…}     mark <name> x y z
terrain <art> …    flatten x0 z0 x1 z1 [y n] [soft n]    road x z x z … <m> [width n]    (Bauwerke bleiben dabei stehen)
Zäune, Mauern, Scheiben und Treppen verbinden sich von selbst.
BEFEHLE
bau check f.bau [--light] [--json]     schwebende und lose Teile, halbe Türen, Räume ohne Eingang, kahle Wände, dunkle Böden
bau render f.bau [--view se,nw|top|yaw,pitch] [--night] [--keep "y<5"] [--zoom 2 --center x,y,z] [--assets <mod-res>] -o b.png
bau cut f.bau y=3        Grundriss als Text      bau info f.bau      Blockliste
bau build f.bau -o x.nbt -o x.schem              bau pack f.bau --res src/main/resources --modid m --biomes "#minecraft:is_forest"
bau model f.bau          Bauwerk als kleines Modell          Eingaben auch: .nbt .schem .json
GUTE BAUWERKE: klare Silhouette (Turm, Dach mit Überstand), Sockel/Ecke/Rand aus anderem Stein, Wände mit Tiefe (Pfeiler, Nischen),
ein Hauptstein je Fläche, jeder Raum mit Eingang, Licht und Zweck, Vorplatz und Weg. Nichts schwebt.
"##;

const TERRAIN: &str = r##"terrain <art> --size BxHxT --seed n [--set "…"] -o x.nbt|.schem|.json|.png|.r16 [--render bild.png] [--file höhen.png]
Arten: plains hills alpine mesa canyon dunes volcano crater islands floating cavern
--set (wie die .bau-Zeile terrain): base n  height n  scale n  erosion 0..10  sea n | dry  caves [0..1]  snow n
      top|under|rock|steep|beach|fluid <mischung>          z. B. --set "top moss_block*4|grass_block" --set "sea 20"
.png/.r16 = 16-Bit-Höhenbild für Unreal (1009x64x1009), Unity, Godot, Blender. --file liest ein Graustufenbild als Höhen.
Im Bauplan: terrain hills base 6 height 16 / flatten 20 20 40 40 soft 8 / dann bauen, road und scatter.
Zuerst mit --render ansehen, seed wechseln, erst dann bauen. Grösste Struktur im Spiel ohne Jigsaw: 48x48x48 je Teil.
"##;

const SCHLEIFEN: &str = r##"let r = 6                 Wert            {r*2+1}      Formel an jeder Stelle, ohne Leerzeichen
repeat i 0 5 [step 2]     … end           i = 0,1,…,5
if i%2==0 … else … end                    Vergleiche == != < <= > >=, Rest %
part säule x z … end      use säule 3 {r} Bauteil mit Angaben
include umr/teile         Bauteile aus einem Add-on (Datei addons/umr/parts/teile.bf oder .bau)
Funktionen: sin cos atan2 (Grad) sqrt abs floor ceil round pow min max rand(a,b,saat) pi
Beispiel Ring aus 8 Stacheln:  repeat i 0 7 / let a = i*45 / cube s{i} size 1 4 1 at {cos(a)*5} 8 {sin(a)*5} / end
"##;

const ADDON: &str = r##"Ein Add-on ist ein Ordner addons/<name>/ mit addon.json, nur Daten, kein Programmcode. Gesucht wird in addons/ hier und
darüber sowie in BLOCKFORGE_ADDONS; minecraft und umr sind eingebaut. Anlegen: addon new <name>. Ansehen: addon list, addon info <name>.
profiles   Stilregeln für check --profile <addon>/<profil>: min_bones_per_cube min_cube max_cubes max_bones texture_max texture_min
           power_of_two contrast_min contrast_max confetti_max (Prozent einzelner Tupfer) max_colors slits clips bones max_thickness eyes_flush
palettes   Farbreihen dunkel -> hell für tex --ramp <addon>/<name>
materials  Materialregeln für paint --mat-set <addon>/<name>
recipes    {about, params: {in: null, out: "{in}.png"}, steps: ["check {in}", "render {in} -o {out}"]}; addon run <addon>/<rezept> in=x.bf
parts/     Bauteile für include        templates/   Vorlagen für new <addon>/<vorlage> <name>
"##;

const NETZ: &str = r##"mesh skulptur.glb --height 32 --cell 2 --colors 8 [--bf]     Netz -> Minecraft-Würfel (cell 2 = grob und eckig, 1 = fein)
mesh skulptur.glb --blocks statue.nbt --height 20 [--only stone,andesite,oak_planks]     Netz -> Blöcke; --hollow lässt innen Luft
Das Netz schaut nach glTF-Regel nach +z; sonst --front-minus-z. Gelesen werden .glb/.gltf mit Material-, Punkt- und PNG-Farben.
Nicht übernommen: Skelett, Animation, Draco, prozedurale Farben (Sculta, Bob: Farbe mit mat("name", color=(r,g,b)) setzen, Anteile 0..1 wie in CSS, also hex/255).
Sculta: sculta eval --scene --out s.glb s.pipe (ohne --scene kommt nur das letzte Teil). Danach mesh, check, render.
Umgekehrt: gltf m.bf -o m.glb und bau model f.bau bringen eigene Modelle nach Blender, Sculta, Unreal oder three.js.
"##;

/// Core text with the list of chapters.
pub fn core() -> String {
    let list: Vec<String> = TOPICS.iter().map(|t| format!("  {:<10} {}", t.0, t.1)).collect();
    format!("{CORE}KAPITEL\n{}\n  {:<10} alles auf einmal\n", list.join("\n"), "alles")
}

pub fn topic(name: &str) -> Option<String> {
    if name == "alles" {
        return Some(core() + "\n" + &TOPICS.iter().map(|t| t.2).collect::<Vec<_>>().join("\n"));
    }
    TOPICS.iter().find(|t| t.0 == name).map(|t| t.2.to_string())
}

#[cfg(test)]
mod tests {
    #[test]
    fn chapters_exist_and_the_core_is_short() {
        assert!(super::core().len() < 3000, "{}", super::core().len());
        for t in super::TOPICS {
            assert!(super::topic(t.0).unwrap().len() < 6500, "{}", t.0);
        }
        assert!(super::topic("alles").unwrap().contains("ABLAUF") && super::topic("x").is_none());
    }

    #[test]
    fn example_in_the_model_chapter_is_clean() {
        let t = super::topic("modell").unwrap();
        let src = &t[t.find("model wolf").unwrap()..t.find("Regeln:").unwrap()];
        let m = crate::compile(src).unwrap();
        let d = crate::validate::check(&m);
        assert!(d.is_empty(), "{d:?}");
    }
}
