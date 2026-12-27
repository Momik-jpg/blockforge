mod cmd_bau;
mod cmd_mehr;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand, ValueEnum};

use blockforge::{anim, build, load, mcp, model::Model, render, scene, studio, texture, validate, web};

#[derive(Parser)]
#[command(name = "blockforge", version, about = "GeckoLib-Modelle aus einer Textbeschreibung bauen")]
pub(crate) struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Clone, Copy, ValueEnum)]
enum Target {
    /// GeckoLib 4 (MC 1.20.1/1.21.1): assets/<modid>/geo/
    Gl4,
    /// GeckoLib 5 (MC 1.21.5+): assets/<modid>/geckolib/models/
    Gl5,
}

/// Where the toolbox commands write their result (.geo.json, .animation.json, .png, _glowmask.png).
#[derive(clap::Args, Clone)]
struct OutArgs {
    /// Zielordner (Standard: neben der Eingabe)
    #[arg(short, long)]
    out: Option<PathBuf>,
    /// Name des Ergebnisses (Standard: <modell>_<befehl>)
    #[arg(long)]
    name: Option<String>,
    /// Zusätzlich eine .bf schreiben (Textur als Datei verknüpft)
    #[arg(long)]
    bf: bool,
    /// Textur der Eingabe (sonst automatisch gesucht)
    #[arg(long)]
    texture: Option<PathBuf>,
}

#[derive(Clone, Copy, clap::ValueEnum)]
enum BbFormatArg {
    Geckolib,
    Bedrock,
}

impl From<BbFormatArg> for blockforge::export::bbmodel::BbFormat {
    fn from(f: BbFormatArg) -> Self {
        match f {
            BbFormatArg::Geckolib => Self::Geckolib,
            BbFormatArg::Bedrock => Self::Bedrock,
        }
    }
}

#[derive(Subcommand)]
enum Cmd {
    /// .bf -> .geo.json (bricht bei Fehlern aus `check` ab)
    Build {
        input: PathBuf,
        /// Ausgabedatei; Standard: <modell>.geo.json neben der Eingabe
        #[arg(short, long)]
        out: Option<PathBuf>,
        /// Statt -o: in einen Mod-Ressourcenordner schreiben (z. B. src/main/resources)
        #[arg(long, requires = "modid", conflicts_with = "out")]
        assets: Option<PathBuf>,
        #[arg(long)]
        modid: Option<String>,
        #[arg(long, value_enum, default_value = "gl4")]
        target: Target,
        /// Auch bei Warnungen nicht abbrechen (Fehler brechen immer ab)
        #[arg(long)]
        force: bool,
    },
    /// Prüft eine .bf oder .geo.json auf typische Modellfehler
    Check {
        input: PathBuf,
        /// Ausgabe als JSON (für Skripte und KI)
        #[arg(long)]
        json: bool,
        /// schmale Spalten suchen, durch die man aus acht Richtungen hindurchsieht
        #[arg(long)]
        slits: bool,
        /// Zusätzliche Regeln: umr = UMR-Styleguide (Rig, 1-px-Minimum, Texturgrösse, Kontrast) oder <addon>/<profil>
        #[arg(long)]
        profile: Option<String>,
        /// Eine Zeile je Art von Fund und je Animation, statt jeder einzelnen Meldung
        #[arg(long, conflicts_with = "json")]
        summary: bool,
    },
    /// Zeigt Bone-Baum, Würfel und Texturbelegung
    Info {
        input: PathBuf,
        /// Ausgabe als JSON (für Skripte und KI)
        #[arg(long)]
        json: bool,
    },
    /// Vorschaubild als PNG wie aus Blender, ohne GPU (Standard: 2x2-Blatt vorne | Seite / oben | schräg)
    Render {
        input: PathBuf,
        /// Ausgabedatei; Standard: <modell>_preview.png neben der Eingabe
        #[arg(short, long)]
        out: Option<PathBuf>,
        /// sheet, front, back, side/right, left, top, bottom, iso, iso-left, iso-back, viewer; mehrere mit Komma = Blatt
        #[arg(long, default_value = "sheet")]
        view: String,
        /// Freie Kamera yaw,pitch in Grad (0,0 = von vorne; 90,0 = von rechts; 35,25 = schräg); mehrfach = Blatt
        #[arg(long, allow_hyphen_values = true)]
        cam: Vec<String>,
        /// Näher heran (2 = doppelt so gross)
        #[arg(long, default_value_t = 1.0)]
        zoom: f64,
        /// Bildmitte auf diesen Modellpunkt x,y,z (Nahaufnahme zusammen mit --zoom)
        #[arg(long, allow_hyphen_values = true)]
        center: Option<String>,
        /// Rundum-Blatt mit N Ansichten (z. B. 8)
        #[arg(long)]
        turntable: Option<u32>,
        /// Neigung für --turntable in Grad
        #[arg(long, default_value_t = 15.0, allow_hyphen_values = true)]
        pitch: f64,
        /// Bilder pro Zeile im Blatt
        #[arg(long)]
        cols: Option<u32>,
        /// Bone drehen, z. B. --pose right_arm=-90,0,0 (Grad, mehrfach möglich)
        #[arg(long)]
        pose: Vec<String>,
        /// Kantenlänge pro Ansicht in Pixeln
        #[arg(long, default_value_t = 256)]
        size: u32,
        /// Pose aus dieser Animation nehmen (Name wie in der .bf)
        #[arg(long)]
        anim: Option<String>,
        /// Zeitpunkt in Sekunden für --anim
        #[arg(long, default_value_t = 0.0)]
        time: f64,
        /// Ohne Textur, jeder Bone in einer Farbe
        #[arg(long)]
        flat: bool,
        /// Mit dem Testmuster (R L O U V H) statt der echten Textur
        #[arg(long, conflicts_with = "flat")]
        uv_test: bool,
        /// Nahansicht: Kamera auf diesen Bone und alles, was daran hängt (z. B. --focus head)
        #[arg(long)]
        focus: Option<String>,
        /// Filmstreifen: so viele gleichmässig verteilte Zeitpunkte von --anim (2 bis 12)
        #[arg(long, requires = "anim")]
        frames: Option<u32>,
        /// Vorher-nachher: diese ältere Fassung links bzw. oben, mit derselben Kamera
        #[arg(long)]
        compare: Option<PathBuf>,
        /// Ohne Licht (Farben wie im blockforge-Viewer / Minecraft-Vollhelligkeit)
        #[arg(long)]
        unlit: bool,
        /// Umgebungsverdeckung im Bild (0..1, z. B. 0.6)
        #[arg(long)]
        ao: Option<f64>,
        /// Hintergrund durchsichtig (RGBA-PNG)
        #[arg(long)]
        transparent: bool,
        /// Kantenglättung 1..4 (2 = schöner, 4x so viel Rechenzeit)
        #[arg(long, default_value_t = 1)]
        aa: u32,
        /// Keine Umrisslinien
        #[arg(long)]
        no_outline: bool,
        /// Andere Textur (sonst neben der .geo.json oder aus der .bf)
        #[arg(long)]
        texture: Option<PathBuf>,
    },
    /// Blockbench-Projekt (.bbmodel, GeckoLib-Format) mit Textur und Animationen
    Bbmodel {
        input: PathBuf,
        /// Standard: <modell>.bbmodel neben der Eingabe
        #[arg(short, long)]
        out: Option<PathBuf>,
        /// geckolib = mit Easing, braucht in Blockbench das GeckoLib-Plugin; bedrock = öffnet ohne Plugin
        #[arg(long, value_enum, default_value_t = BbFormatArg::Geckolib)]
        format: BbFormatArg,
    },
    /// Schreibt nur die Textur als PNG (aus den Farben der .bf)
    Texture {
        input: PathBuf,
        #[arg(short, long)]
        out: Option<PathBuf>,
        /// Testmuster: jede Seite eigene Farbe und Buchstabe
        /// (R=rechts, L=links, O=oben, U=unten, V=vorne, H=hinten)
        #[arg(long)]
        uv_test: bool,
    },
    /// Eine HTML-Datei mit 3D-Ansicht und Animations-Player (ohne Internet, ohne Server)
    Web {
        input: PathBuf,
        #[arg(short, long)]
        out: Option<PathBuf>,
        /// Startansicht: yaw,pitch in Grad (Standard 35,20), 0,0 = von vorne
        #[arg(long, allow_hyphen_values = true)]
        cam: Option<String>,
        /// Startvergrösserung (1 = ganzes Modell im Bild)
        #[arg(long, default_value_t = 1.0)]
        zoom: f64,
        /// Animation, die beim Öffnen läuft (Standard: die erste)
        #[arg(long)]
        anim: Option<String>,
    },
    /// Neue .bf aus einer Vorlage (ohne Vorlage: Liste anzeigen)
    New {
        /// biped, quadruped, flyer, spider, slime
        template: Option<String>,
        /// Modellname (Standard: Name der Vorlage)
        name: Option<String>,
        #[arg(short, long)]
        out: Option<PathBuf>,
        #[arg(long)]
        force: bool,
    },
    /// Bestehendes Modell (.geo.json, optional .animation.json und Textur) in eine .bf umwandeln
    Import {
        input: PathBuf,
        /// Ziel-.bf; Standard: <modell>.bf neben der Eingabe
        #[arg(short, long)]
        out: Option<PathBuf>,
        /// .animation.json; Standard: wird neben der Datei oder in ../animations gesucht
        #[arg(long)]
        anim: Option<PathBuf>,
        /// Textur-PNG; Standard: wird neben der Datei oder in ../textures/entity gesucht
        #[arg(long)]
        texture: Option<PathBuf>,
        /// Überschreibt eine bestehende .bf
        #[arg(long)]
        force: bool,
    },
    /// Umgebungsverdeckung (AO) in die Textur backen: dunkle Fugen, Achseln, unter dem Kiefer
    BakeAo {
        input: PathBuf,
        #[command(flatten)]
        out: OutArgs,
        /// Wie dunkel ganz verdeckte Texel werden (0..1)
        #[arg(long, default_value_t = 0.5)]
        strength: f64,
        /// Wie weit (Modellpixel) nach Verdeckern gesucht wird
        #[arg(long, default_value_t = 2.5)]
        reach: f64,
        #[arg(long, default_value_t = 24)]
        rays: usize,
        #[arg(long, default_value_t = 0.8)]
        gain: f64,
        /// Zusätzlich Licht von oben einbacken (0..1)
        #[arg(long, default_value_t = 0.0)]
        top_light: f64,
    },
    /// Alle Flächen auf eigene UV-Felder in hoher Auflösung umpacken (Per-Face-UV), alte Textur bleibt erhalten
    Repack {
        input: PathBuf,
        #[command(flatten)]
        out: OutArgs,
        /// Texel pro Modellpixel
        #[arg(long, default_value_t = 4.0)]
        density: f64,
        /// Atlasbreite (0 = automatisch)
        #[arg(long, default_value_t = 0)]
        width: u32,
        /// Höhe nicht auf Zweierpotenz runden
        #[arg(long)]
        no_pow2: bool,
    },
    /// Flächen mit Materialien bemalen: --mat "body=scales" --mat "kopf.auge*=eye" --mat "bauch*@front=plates:#e8d4b0"
    Paint {
        input: PathBuf,
        #[command(flatten)]
        out: OutArgs,
        /// Regel auswahl=material[:#farbe][:zellgrösse]; die letzte passende Regel gewinnt (mehrfach)
        #[arg(long = "mat")]
        mats: Vec<String>,
        /// Materialsatz aus einem Add-on: <addon>/<name>; --mat gilt danach
        #[arg(long)]
        mat_set: Option<String>,
        /// Vorher umpacken mit dieser Dichte (Texel pro Modellpixel), empfohlen 4-10
        #[arg(long)]
        repack: Option<f64>,
        /// Danach AO backen (Stärke 0..1)
        #[arg(long)]
        ao: Option<f64>,
        /// Materialliste anzeigen
        #[arg(long)]
        list: bool,
    },
    /// Modelle zusammensetzen: Basis + Teile, Texturen gestapelt, gleiche Knochen geteilt
    Merge {
        /// Basis zuerst, dann die Teile (.bf oder .geo.json)
        inputs: Vec<PathBuf>,
        #[command(flatten)]
        out: OutArgs,
        /// Schnittbox x0,y0,z0,x1,y1,z1: Basis-Würfel mit Mitte darin fallen weg (mehrfach)
        #[arg(long, allow_hyphen_values = true)]
        cut: Vec<String>,
    },
    /// Spielfertig in einen Mod-Ressourcenordner: Geo, Animationen, Textur (Zweierpotenz), Glowmask, Prüfung
    Pack {
        input: PathBuf,
        /// Ressourcenordner, z. B. ..\UMR\src\main\resources
        #[arg(long)]
        assets: PathBuf,
        #[arg(long, default_value = "usless_mobs")]
        modid: String,
        /// Mob-ID (Dateiname); Standard: Modellname
        #[arg(long)]
        id: Option<String>,
        #[arg(long, value_enum, default_value = "gl4")]
        target: Target,
        /// Textur nicht auf Zweierpotenz auffüllen
        #[arg(long)]
        no_pow2: bool,
    },
    /// glTF-Binärdatei (.glb) mit Knochen, Textur, Leuchten und allen Animationen (für Blender, three.js, Godot)
    Gltf {
        input: PathBuf,
        #[arg(short, long)]
        out: Option<PathBuf>,
        /// Abtastrate der Animationen
        #[arg(long, default_value_t = 24.0)]
        fps: f64,
        #[arg(long)]
        texture: Option<PathBuf>,
    },
    /// Wavefront .obj + .mtl + .png (Ruhepose)
    Obj {
        input: PathBuf,
        #[arg(short, long)]
        out: Option<PathBuf>,
        #[arg(long)]
        texture: Option<PathBuf>,
    },
    /// Referenzbild gegen Modell: Umriss-IoU, Farbabweichung, Differenzbild (blau fehlt, rot zu viel)
    Compare {
        input: PathBuf,
        /// Referenzbild (PNG)
        reference: PathBuf,
        /// Ansicht[@x,y,b,h] im Bild, z. B. side@0,0,512,400 (mehrfach); Ansicht wie bei render oder yaw,pitch
        #[arg(long, default_value = "front")]
        view: Vec<String>,
        /// Weichrand in Bildpixeln, der in der zweiten IoU nicht zählt
        #[arg(long, default_value_t = 2)]
        tol: i32,
        /// Toleranz für den Bildhintergrund (0..255)
        #[arg(long, default_value_t = 40.0)]
        bg_tol: f64,
        /// Fester Massstab: Bildpixel pro Modellpixel (sonst automatisch über die Höhe)
        #[arg(long)]
        scale: Option<f64>,
        /// Differenzbild; Standard: <modell>_diff.png
        #[arg(short, long)]
        out: Option<PathBuf>,
        #[arg(long)]
        anim: Option<String>,
        #[arg(long, default_value_t = 0.0)]
        time: f64,
        #[arg(long)]
        json: bool,
        #[arg(long)]
        texture: Option<PathBuf>,
    },
    /// Modell aus Referenzansichten schnitzen (Visual Hull), Farben aus der Ansicht, die auf die Fläche schaut
    Carve {
        /// Ansicht=bild.png[@x,y,b,h], z. B. front=vorne.png side=bogen.png@512,0,512,400 top=oben.png
        views: Vec<String>,
        #[command(flatten)]
        out: OutArgs,
        /// Modellhöhe in Modellpixeln
        #[arg(long, default_value_t = 32.0)]
        height: f64,
        /// Zellgrösse in Modellpixeln (0.5 = feiner, mehr Würfel)
        #[arg(long, default_value_t = 1.0)]
        cell: f64,
        #[arg(long, default_value_t = 40.0)]
        bg_tol: f64,
        /// Bildpixel Toleranz am Umriss
        #[arg(long, default_value_t = 1)]
        slack: i32,
    },
    /// MagicaVoxel .vox importieren (Würfel zusammengefasst, Farben exakt per Per-Face-UV)
    Vox {
        input: PathBuf,
        #[command(flatten)]
        out: OutArgs,
        /// Grösse eines Voxels in Modellpixeln
        #[arg(long, default_value_t = 1.0)]
        cell: f64,
    },
    /// 3D-Netz (.glb/.gltf aus Bob, Sculta, Blender, Meshy …) in Minecraft-Würfel oder Blöcke umwandeln
    Mesh {
        input: PathBuf,
        #[command(flatten)]
        out: OutArgs,
        /// Höhe des Ergebnisses in Modellpixeln (mit --blocks: in Blöcken)
        #[arg(long, default_value_t = 32.0)]
        height: f64,
        /// Kantenlänge eines Würfels in Modellpixeln: 2 = grobe, eckige Minecraft-Form
        #[arg(long, default_value_t = 1.0)]
        cell: f64,
        /// auf so viele ruhige Farben verringern (0 = alle)
        #[arg(long, default_value_t = 8)]
        colors: usize,
        /// Bauwerk statt Modell: .nbt, .schem oder .json schreiben, jede Farbe wird zum ähnlichsten Block
        #[arg(long)]
        blocks: Option<PathBuf>,
        /// nur diese Blöcke verwenden, z. B. stone,andesite,oak_planks
        #[arg(long)]
        only: Option<String>,
        /// das Netz schaut nach -z statt nach +z (glTF-Regel)
        #[arg(long)]
        front_minus_z: bool,
        /// innen hohl lassen
        #[arg(long)]
        hollow: bool,
    },
    /// Animations-Werkzeuge: mirror (rechts -> links), bake (lineare Keys), simplify (weniger Keys), speed, gen (Clips erzeugen), walk (Füsse stehen fest)
    Anim {
        /// mirror, bake, simplify, speed, gen, walk (Gang mit feststehenden Füssen) oder ground (Füsse aus dem Boden heben)
        action: String,
        input: PathBuf,
        #[command(flatten)]
        out: OutArgs,
        /// Nur dieser Clip (gen: idle, walk, fly, attack, roar, hurt oder death)
        #[arg(long)]
        clip: Option<String>,
        /// mirror: von links nach rechts statt rechts nach links
        #[arg(long)]
        from_left: bool,
        /// mirror: zeitversetzt (Sekunden), z. B. halber Laufzyklus
        #[arg(long, default_value_t = 0.0, allow_hyphen_values = true)]
        offset: f64,
        /// bake: Keys pro Sekunde
        #[arg(long, default_value_t = 20.0)]
        fps: f64,
        /// simplify: erlaubte Abweichung in Grad bzw. Pixeln (Skalierung: ein Zehntel davon)
        #[arg(long, default_value_t = 0.25)]
        tol: f64,
        /// speed: Faktor (2 = doppelt so schnell)
        #[arg(long, default_value_t = 1.0)]
        factor: f64,
        /// gen: Länge in Sekunden
        #[arg(long, default_value_t = 1.2)]
        length: f64,
        /// gen: Stärke der Bewegung
        #[arg(long, default_value_t = 1.0)]
        amp: f64,
        /// ground: das ganze Tier heben statt jedes Bein einzeln
        #[arg(long)]
        body: bool,
    },
    /// Java-Edition-Block/Item-Modell (.json + .png), mit Anzeige-Einstellungen (Hand, GUI, Boden)
    Java {
        input: PathBuf,
        /// Ziel-.json (Standard: <modell>.json neben der Eingabe)
        #[arg(short, long)]
        out: Option<PathBuf>,
        /// Textur-ID im Modell, z. B. usless_mobs:block/glutlampe
        #[arg(long)]
        id: Option<String>,
        /// Item statt Block (andere Anzeige-Einstellungen)
        #[arg(long)]
        item: bool,
        /// Direkt in einen Ressourcenordner (…/src/main/resources), braucht --modid
        #[arg(long)]
        assets: Option<PathBuf>,
        #[arg(long)]
        modid: Option<String>,
        #[arg(long)]
        texture: Option<PathBuf>,
    },
    /// Umwandeln nach Dateiendung: .geo.json .bbmodel .glb .obj .bf .json (Java) .html .png
    Convert {
        input: PathBuf,
        /// Zieldatei; das Format folgt aus der Endung
        output: PathBuf,
        #[arg(long)]
        texture: Option<PathBuf>,
    },
    /// Bearbeiten: --move, --scale, --rename alt=neu, --delete bone, --parent bone=eltern, --rotate bone=x,y,z, --ground
    Edit {
        input: PathBuf,
        #[command(flatten)]
        out: OutArgs,
        /// ganzes Modell verschieben: dx,dy,dz
        #[arg(long = "move")]
        mv: Option<String>,
        /// ganzes Modell skalieren (um 0,0,0; Textur bleibt)
        #[arg(long)]
        scale: Option<f64>,
        #[arg(long)]
        rename: Vec<String>,
        #[arg(long)]
        delete: Vec<String>,
        /// bone=eltern (eltern leer = oberste Ebene)
        #[arg(long)]
        parent: Vec<String>,
        /// bone=x,y,z Ruhedrehung setzen
        #[arg(long)]
        rotate: Vec<String>,
        /// auf den Boden stellen und mittig ausrichten
        #[arg(long)]
        ground: bool,
    },
    /// Verdeckte Würfel und Flächen entfernen (wie das Blockbench-Optimize-Plugin, bewegungssicher)
    Optimize {
        input: PathBuf,
        #[command(flatten)]
        out: OutArgs,
    },
    /// Textur-Werkzeuge: Farbvarianten (--hue/--sat/--bright/--tint) und --resize BxH
    Tex {
        input: PathBuf,
        #[command(flatten)]
        out: OutArgs,
        /// Farbton drehen, Grad
        #[arg(long, default_value_t = 0.0, allow_hyphen_values = true)]
        hue: f64,
        #[arg(long, default_value_t = 1.0)]
        sat: f64,
        #[arg(long, default_value_t = 1.0)]
        bright: f64,
        /// Tönung #rrggbb
        #[arg(long)]
        tint: Option<String>,
        /// Stärke der Tönung 0..1
        #[arg(long, default_value_t = 0.5)]
        tint_amount: f64,
        /// auch leuchtende Texel umfärben
        #[arg(long)]
        glow_too: bool,
        /// Farben nach Helligkeit neu verteilen: "#dunkel,#mittel,#hell" oder <addon>/<farbreihe>
        #[arg(long)]
        ramp: Option<String>,
        /// nur Farben nahe #rrggbb ändern (mit --ramp)
        #[arg(long)]
        near: Option<String>,
        /// wie nahe, 0 bis 441
        #[arg(long, default_value_t = 60.0)]
        range: f64,
        /// auf so viele ruhige Farben verringern
        #[arg(long)]
        colors: Option<usize>,
        /// Farben mit Anteil auflisten, nichts ändern
        #[arg(long)]
        list: bool,
        /// neue Bildgrösse BxH (UV bleibt, nur Auflösung ändert sich)
        #[arg(long)]
        resize: Option<String>,
    },
    /// Inventarsymbol: durchsichtig, zugeschnitten, dunkler Rand, wenige Farben
    Icon(cmd_mehr::IconArgs),
    /// Gezeichnetes Item (Schwert, Schlüssel) als flaches 3D-Modell mit den Originalpixeln
    Sprite(cmd_mehr::SpriteArgs),
    /// Trefferbox für Kreaturen, Reichweite der Angriffe, VoxelShape für Blöcke
    Hitbox {
        input: PathBuf,
        /// VoxelShape aus höchstens so vielen Quadern
        #[arg(long, default_value_t = 6)]
        boxes: usize,
        #[arg(long)]
        json: bool,
    },
    /// Add-ons: Regeln, Farben, Bauteile, Vorlagen und Rezepte für ein Projekt
    Addon {
        #[command(subcommand)]
        cmd: cmd_mehr::AddonCmd,
    },
    /// Mehrere Befehle in einem Aufruf: Datei mit einer Zeile je Befehl, - oder -c "befehl" (mehrfach)
    Batch {
        file: Option<PathBuf>,
        #[arg(short = 'c', long = "command")]
        command: Vec<String>,
        /// nach einem Fehler weitermachen
        #[arg(long)]
        keep: bool,
    },
    /// Bauwerke und Landschaften: .bau, .nbt, .schem, Plan-.json bauen, prüfen, ansehen, schneiden, in die Welt bringen
    Bau {
        #[command(subcommand)]
        cmd: cmd_bau::BauCmd,
    },
    /// Landschaft erzeugen (als Bauplan, Höhenbild oder Bild): plains hills alpine mesa canyon dunes volcano crater islands floating cavern
    Terrain(cmd_bau::TerrainArgs),
    /// Kurze Sprach- und Befehlsreferenz für KI-Assistenten (wie `sculta spec`)
    Spec {
        /// modell, werkstatt, bau, terrain, schleifen, addon, netz oder alles
        topic: Option<String>,
    },
    /// MCP-Server über stdio für KI-Assistenten (Claude Code u. a.)
    Mcp {
        /// Nur Dateien in diesem Ordner dürfen gelesen und geschrieben werden (Standard: aktueller Ordner)
        #[arg(long)]
        root: Option<PathBuf>,
    },
    /// Live-Ansicht im Browser: lädt neu, sobald die .bf gespeichert wird (mit --lan auch auf dem Handy im selben WLAN)
    Serve {
        input: PathBuf,
        #[arg(long, default_value_t = 8765)]
        port: u16,
        /// Auch im lokalen Netz erreichbar machen (z. B. Handy im selben WLAN). Der Server liefert nur diese Ansicht aus.
        #[arg(long)]
        lan: bool,
    },
}

struct Imported {
    model: Model,
    texture: Option<PathBuf>,
    notes: Vec<String>,
}

/// Loads a .geo.json and finds its animation file and texture next to it or in the usual
/// GeckoLib folders (geo/ -> ../animations, ../textures/entity).
fn import_files(input: &Path, anim_file: Option<PathBuf>, tex_file: Option<PathBuf>) -> anyhow::Result<Imported> {
    let text = blockforge::sandbox::read_string(input)?;
    let k = blockforge::foreign::kind(input, &text);
    if matches!(k, blockforge::foreign::Kind::BbModel | blockforge::foreign::Kind::Java) {
        // Blockbench project or Java model: texture is embedded/resolved, write it next to the input
        let l = blockforge::load_any(input)?;
        let texture = match (tex_file, l.tex) {
            (Some(t), _) => Some(t),
            (None, Some(t)) => {
                let p = base_dir(input).join(format!("{}.png", l.model.name));
                t.write_png(&p)?;
                eprintln!("Textur geschrieben: {}", p.display());
                Some(p)
            }
            (None, None) => None,
        };
        return Ok(Imported { model: l.model, texture, notes: l.notes });
    }
    let v: serde_json::Value = serde_json::from_str(&text)?;
    let mut m = blockforge::export::geo::from_json(&v).map_err(anyhow::Error::msg)?;
    let mut notes = Vec::new();
    if m.has_mesh {
        notes.push("Das Modell enthält Meshes; GeckoLib zeichnet sie nicht, die .bf lässt sie weg".into());
    }
    let dir = base_dir(input);
    let stem = input.file_name().and_then(|f| f.to_str()).unwrap_or("").trim_end_matches(".json").trim_end_matches(".geo").to_string();
    let find = |cands: Vec<PathBuf>| cands.into_iter().find(|p| p.is_file());
    let anim_path = anim_file.or_else(|| {
        find(vec![
            dir.join(format!("{stem}.animation.json")),
            dir.join("..").join("animations").join(format!("{stem}.animation.json")),
            dir.join("..").join("..").join("animations").join(format!("{stem}.animation.json")),
        ])
    });
    if let Some(p) = &anim_path {
        let a: serde_json::Value = serde_json::from_str(&blockforge::sandbox::read_string(p)?)?;
        notes.extend(blockforge::import::animations_from_json(&mut m, &a));
        eprintln!("Animationen aus {}", p.display());
    }
    let texture = tex_file.or_else(|| {
        find(vec![
            dir.join(format!("{stem}.png")),
            dir.join("..").join("textures").join("entity").join(format!("{stem}.png")),
            dir.join("..").join("..").join("textures").join("entity").join(format!("{stem}.png")),
        ])
    });
    if let Some(t) = &texture {
        eprintln!("Textur {}", t.display());
    }
    Ok(Imported { model: m, texture, notes })
}

/// Path of `p` as seen from `dir`: just the file name when it is in `dir`, otherwise absolute.
fn relative_to(p: &Path, dir: &Path) -> String {
    let abs = |x: &Path| std::path::absolute(x).unwrap_or_else(|_| x.to_path_buf());
    let (p, d) = (abs(p), abs(dir));
    match p.strip_prefix(&d) {
        Ok(rel) => rel.to_string_lossy().replace('\\', "/"),
        Err(_) => p.to_string_lossy().replace('\\', "/"),
    }
}

/// JSON equality with a tolerance of 1e-4 for numbers.
fn json_close(a: &serde_json::Value, b: &serde_json::Value) -> bool {
    use serde_json::Value::*;
    match (a, b) {
        (Number(x), Number(y)) => (x.as_f64().unwrap_or(0.0) - y.as_f64().unwrap_or(0.0)).abs() < 1e-4,
        (Array(x), Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| json_close(p, q)),
        (Object(x), Object(y)) => x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| json_close(v, w))),
        _ => a == b,
    }
}

fn sorted_bones(m: &Model) -> Vec<serde_json::Value> {
    let v = blockforge::export::geo::to_json(m);
    let mut b = v["minecraft:geometry"][0]["bones"].as_array().cloned().unwrap_or_default();
    b.sort_by_key(|x| x["name"].as_str().unwrap_or("").to_string());
    b
}

fn base_dir(input: &Path) -> &Path {
    input.parent().unwrap_or(Path::new("."))
}

fn write_file(path: &Path, text: &str) -> anyhow::Result<()> {
    if let Some(dir) = path.parent() {
        if !dir.as_os_str().is_empty() {
            blockforge::sandbox::create_dir_all(dir)?;
        }
    }
    blockforge::sandbox::write(path, text)?;
    println!("geschrieben: {}", path.display());
    Ok(())
}

fn main() -> ExitCode {
    // `run` is one big match over all commands; unoptimized builds on Windows (1 MB main-thread
    // stack) overflow it, so it runs on a thread with a roomy stack.
    let worker = std::thread::Builder::new().stack_size(64 << 20).spawn(|| match run(Cli::parse()) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("FEHLER {e:#}");
            ExitCode::from(2)
        }
    });
    match worker.map(|h| h.join()) {
        Ok(Ok(code)) => code,
        Ok(Err(_)) => ExitCode::from(101), // panic, message already printed
        Err(e) => {
            eprintln!("FEHLER Thread konnte nicht starten: {e}");
            ExitCode::from(2)
        }
    }
}

fn run(cli: Cli) -> anyhow::Result<ExitCode> {
    match cli.cmd {
        Cmd::Bau { cmd } => cmd_bau::bau(cmd),
        Cmd::Icon(a) => cmd_mehr::icon(a),
        Cmd::Sprite(a) => cmd_mehr::sprite(a),
        Cmd::Hitbox { input, boxes, json } => cmd_mehr::hitbox(&input, boxes, json),
        Cmd::Addon { cmd } => cmd_mehr::addon(cmd),
        Cmd::Batch { file, command, keep } => cmd_mehr::batch(file, command, keep),
        Cmd::Terrain(a) => cmd_bau::terrain(a),
        Cmd::Build { input, out, assets, modid, target, force } => {
            let m = load(&input)?;
            let diags = validate::check(&m);
            for d in &diags {
                eprintln!("{d}");
            }
            if validate::has_errors(&diags) || (!diags.is_empty() && !force) {
                eprintln!("Abgebrochen. Probleme beheben oder bei reinen Warnungen --force verwenden.");
                return Ok(ExitCode::from(1));
            }
            let opts = build::BuildOpts { out, assets, modid, gl5: matches!(target, Target::Gl5) };
            for p in build::write_all(&m, &input, &opts)? {
                println!("geschrieben: {}", p.display());
            }
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Bbmodel { input, out, format } => {
            let sc = scene::load(&input, None, None)?;
            for n in &sc.notes {
                eprintln!("Hinweis: {n}");
            }
            let v = blockforge::export::bbmodel::to_json_as(&sc.model, &sc.tex, format.into())?;
            let path = out.unwrap_or_else(|| base_dir(&input).join(format!("{}.bbmodel", sc.model.name)));
            anyhow::ensure!(
                blockforge::sandbox::real_path(&path) != blockforge::sandbox::real_path(&input),
                "{} würde die Eingabe überschreiben: mit -o ein anderes Ziel angeben",
                path.display()
            );
            write_file(&path, &serde_json::to_string(&v)?)?;
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Texture { input, out, uv_test } => {
            let m = load(&input)?;
            let tex = if uv_test { texture::debug(&m) } else { texture::for_model(&m, base_dir(&input))? };
            let path = out.unwrap_or_else(|| {
                let suffix = if uv_test { "_uvtest" } else { "" };
                base_dir(&input).join(format!("{}{suffix}.png", m.name))
            });
            tex.write_png(&path)?;
            println!("geschrieben: {}", path.display());
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Check { input, json, profile, summary, slits } => {
            let m = scene::load_model(&input)?;
            let mut diags = validate::check(&m);
            if slits {
                diags.extend(blockforge::modeltools::slits(&m));
            }
            match profile.as_deref() {
                None => {}
                Some(p) if p != "umr" => {
                    let (_, rules) = blockforge::addon::find("Profil", p, |a| &a.profiles)?;
                    let tex = scene::load(&input, None, None).ok().filter(|s| s.tex_path.is_some() || !s.model.look.cube_paint.is_empty() || !s.model.look.bone_colors.is_empty()).map(|s| s.tex);
                    if slits {
                        diags.retain(|d| d.code != "schlitz" || !rules.slits);
                    }
                    diags.extend(rules.check(&m, tex.as_ref()));
                }
                Some(_) => {
                    // contrast only makes sense on a real texture, not on blockforge's placeholder colours
                    let tex = match &m.look.file {
                        Some(_) => texture::for_model(&m, base_dir(&input)).ok(),
                        None if m.look.cube_paint.is_empty() && m.look.bone_colors.is_empty() => None,
                        None => Some(texture::generate(&m)),
                    };
                    diags.extend(validate::umr::check(&m, tex.as_ref()));
                }
            }
            let errors = diags.iter().filter(|d| d.level == validate::Level::Error).count();
            if json {
                let list: Vec<serde_json::Value> = diags.iter().map(|x| serde_json::json!({
                    "level": if x.level == validate::Level::Error { "error" } else { "warning" },
                    "code": x.code, "line": x.line, "message": x.msg
                })).collect();
                println!("{}", serde_json::to_string_pretty(&serde_json::json!({
                    "errors": errors, "warnings": diags.len() - errors, "diagnostics": list
                }))?);
            } else {
                if summary {
                    validate::summary(&diags).iter().for_each(|l| println!("{l}"));
                } else {
                    diags.iter().for_each(|d| println!("{d}"));
                }
                println!("{} Fehler, {} Warnungen", errors, diags.len() - errors);
            }
            Ok(if errors > 0 { ExitCode::from(1) } else { ExitCode::SUCCESS })
        }
        Cmd::Info { input, json } => {
            let m = load(&input)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&mcp::info_json(&m))?);
            } else {
                info(&m);
            }
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Web { input, out, cam, zoom, anim: start } => {
            let sc = scene::load(&input, None, None)?;
            let m = &sc.model;
            let diags = validate::check(m);
            let path = out.unwrap_or_else(|| {
                input.parent().unwrap_or(Path::new(".")).join(format!("{}.html", m.name))
            });
            let (yaw, pitch) = match cam.as_deref() {
                None => (35.0, 20.0),
                Some(c) => c
                    .split_once(',')
                    .and_then(|(y, p)| Some((y.trim().parse::<f64>().ok()?, p.trim().parse::<f64>().ok()?)))
                    .filter(|(y, p)| y.is_finite() && p.is_finite())
                    .ok_or_else(|| anyhow::anyhow!("--cam «{c}»: erwartet yaw,pitch, z. B. -20,12"))?,
            };
            anyhow::ensure!(zoom.is_finite() && zoom > 0.0, "--zoom muss grösser als 0 sein");
            if let Some(a) = &start {
                anyhow::ensure!(m.animations.iter().any(|x| x.name == *a), "Animation «{a}» gibt es nicht");
            }
            let view = web::Start { yaw, pitch: pitch.clamp(-89.0, 89.0), zoom, anim: start };
            write_file(&path, &web::static_page_with(m, &diags, Some(&sc.tex), &view))?;
            println!("Im Browser öffnen: {}", path.display());
            Ok(ExitCode::SUCCESS)
        }
        Cmd::New { template, name, out, force } => {
            let Some(t) = template else {
                println!("Vorlagen:");
                for (n, d, _) in blockforge::templates::TEMPLATES {
                    println!("  {n:<10} {d}");
                }
                for a in &blockforge::addon::all().0 {
                    blockforge::addon::files(a, "templates").iter().for_each(|f| println!("  {}/{f}", a.name));
                }
                println!("\nBeispiel: blockforge new quadruped wolf");
                return Ok(ExitCode::SUCCESS);
            };
            let name = name.unwrap_or_else(|| t.rsplit('/').next().unwrap_or(&t).split('.').next().unwrap_or(&t).to_string());
            let text = match blockforge::templates::instantiate(&t, &name) {
                Some(x) => x,
                None if t.contains('/') => blockforge::templates::renamed(&blockforge::addon::file("templates", &t)?.1, &name),
                None => anyhow::bail!("Vorlage «{t}» gibt es nicht. Liste: blockforge new"),
            };
            // name check etc.
            let bau = blockforge::templates::is_bau(&text);
            if bau {
                blockforge::bau::compile(&text, Path::new("."))?;
            } else {
                blockforge::compile(&text)?;
            }
            let out = out.unwrap_or_else(|| PathBuf::from(format!("{name}.{}", if bau { "bau" } else { "bf" })));
            if out.exists() && !force {
                anyhow::bail!("{} gibt es schon. Mit --force überschreiben.", out.display());
            }
            write_file(&out, &text)?;
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Import { input, out, anim: anim_file, texture: tex_file, force } => {
            let r = import_files(&input, anim_file, tex_file)?;
            let out = out.unwrap_or_else(|| base_dir(&input).join(format!("{}.bf", r.model.name)));
            if out.exists() && !force {
                anyhow::bail!("{} gibt es schon. Mit --force überschreiben oder -o anderen Namen wählen.", out.display());
            }
            let tex_rel = r.texture.as_ref().map(|t| relative_to(t, base_dir(&out)));
            let text = blockforge::import::to_bf(&r.model, tex_rel.as_deref(), &r.notes)?;
            write_file(&out, &text)?;
            for n in &r.notes {
                eprintln!("Hinweis: {n}");
            }
            // proof: the .bf compiles to the same geometry
            let back = blockforge::compile(&text)?;
            // bone order may change (parents first); numbers may differ in the 6th decimal
            let same = json_close(
                &serde_json::Value::Array(sorted_bones(&back)),
                &serde_json::Value::Array(sorted_bones(&r.model)),
            ) && json_close(&blockforge::anim::to_json(&back), &blockforge::anim::to_json(&r.model));
            println!("{}", if same { "Kontrolle: .bf ergibt dieselbe Geometrie ✓" } else { "Kontrolle: Geometrie weicht ab – bitte melden" });
            Ok(if same { ExitCode::SUCCESS } else { ExitCode::from(1) })
        }
        Cmd::Mcp { root } => {
            let root = match root {
                Some(r) => r,
                None => std::env::current_dir()?,
            };
            mcp::run(&root)?;
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Serve { input, port, lan } => {
            web::serve(&input, port, lan)?;
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Render {
            input, out, view, cam, zoom, center, turntable, pitch, cols, pose: pose_args, size, anim: anim_name, time, flat,
            uv_test, unlit, ao, transparent, aa, no_outline, texture: tex_override, focus, frames, compare,
        } => {
            let sc = scene::load(&input, tex_override.as_deref(), None)?;
            if focus.is_some() || frames.is_some() || compare.is_some() {
                // close-up, film strip and before/after use the sheet renderer
                let m = &sc.model;
                let extra = render::parse_pose(&pose_args).map_err(anyhow::Error::msg)?;
                let size = size.clamp(32, 2048);
                let pick = |m: &Model, t: &texture::Texture| -> Option<texture::Texture> {
                    if flat {
                        None
                    } else if uv_test {
                        Some(texture::debug(m))
                    } else {
                        Some(t.clone())
                    }
                };
                let tex = pick(m, &sc.tex);
                let old = match &compare {
                    Some(p) => {
                        let os = scene::load(p, None, None)?;
                        let ot = pick(&os.model, &os.tex);
                        Some((os.model, ot))
                    }
                    None => None,
                };
                let opts = render::PreviewOpts {
                    view: &view,
                    anim: anim_name.as_deref(),
                    time,
                    frames: frames.unwrap_or(0),
                    extra: &extra,
                    focus: focus.as_deref(),
                    size,
                };
                let before = old.as_ref().map(|(om, ot)| render::Shot { model: om, tex: ot.as_ref() });
                let (img, legend) = render::preview(render::Shot { model: m, tex: tex.as_ref() }, before, &opts).map_err(anyhow::Error::msg)?;
                if !legend.is_empty() {
                    println!("{legend}");
                }
                let path = out.unwrap_or_else(|| base_dir(&input).join(format!("{}_preview.png", m.name)));
                render::write_png(&img, &path)?;
                println!("geschrieben: {}", path.display());
                return Ok(ExitCode::SUCCESS);
            }
            let m = &sc.model;
            let pose = pose_from(m, anim_name.as_deref(), time, &pose_args)?;
            let tex = if flat {
                None
            } else if uv_test {
                Some(texture::debug(m))
            } else {
                Some(sc.tex.clone())
            };
            let mut cams: Vec<(String, studio::Camera)> = Vec::new();
            if let Some(n) = turntable {
                for c in studio::turntable(n, pitch, 0.0) {
                    cams.push((format!("{:.0}", c.yaw), c));
                }
            }
            for c in &cam {
                let k = studio::Camera::parse(c).ok_or_else(|| anyhow::anyhow!("--cam «{c}»: erwartet yaw,pitch oder einen Ansichtsnamen"))?;
                cams.push((c.clone(), k));
            }
            if cams.is_empty() {
                let names: Vec<&str> = if view == "sheet" { vec!["front", "side", "top", "iso"] } else { view.split(',').collect() };
                for n in names {
                    let k = studio::Camera::parse(n.trim())
                        .ok_or_else(|| anyhow::anyhow!("--view «{n}»: erlaubt sind sheet, front, back, side, left, top, bottom, iso, iso-left, iso-back, viewer"))?;
                    cams.push((n.to_string(), k));
                }
            }
            let centre = match &center {
                Some(c) => Some(parse_vec3(c).ok_or_else(|| anyhow::anyhow!("--center «{c}»: erwartet x,y,z"))?),
                None => None,
            };
            for c in cams.iter_mut() {
                c.1.zoom = zoom;
                c.1.center = centre;
            }
            let opts = studio::Opts {
                lit: !unlit,
                ao: ao.unwrap_or(0.0),
                transparent,
                outlines: !no_outline,
                aa,
                ..Default::default()
            };
            let size = size.clamp(32, 4096);
            let list: Vec<studio::Camera> = cams.iter().map(|c| c.1.clone()).collect();
            let img = if list.len() == 1 {
                studio::render(m, &pose, &list[0], size, size, tex.as_ref(), &opts)
            } else {
                let cols = cols.unwrap_or(if list.len() == 4 { 2 } else { list.len().min(4) as u32 });
                studio::sheet(m, &pose, &list, size, cols, tex.as_ref(), &opts)
            };
            let path = out.unwrap_or_else(|| base_dir(&input).join(format!("{}_preview.png", m.name)));
            render::write_png(&img, &path)?;
            println!("geschrieben: {}", path.display());
            Ok(ExitCode::SUCCESS)
        }
        Cmd::BakeAo { input, out, strength, reach, rays, gain, top_light } => {
            let mut sc = scene::load(&input, out.texture.as_deref(), None)?;
            let r = blockforge::bake::ambient_occlusion(
                &sc.model,
                &mut sc.tex,
                &blockforge::bake::AoOpts { strength, reach, rays, gain, top_light, ..Default::default() },
            );
            println!("AO: {} Texel, mittlere Abdunklung {:.3}", r.texels, r.mean_dark);
            finish(&sc, &input, &out, "ao")
        }
        Cmd::Repack { input, out, density, width, no_pow2 } => {
            let sc = scene::load(&input, out.texture.as_deref(), None)?;
            let p = blockforge::repack::repack(&sc.model, &sc.tex, &blockforge::repack::RepackOpts { density, width, pow2: !no_pow2, ..Default::default() })?;
            println!("{} Flächen, Atlas {}x{}, {density} Texel/px", p.faces, p.tex.w, p.tex.h);
            let s2 = scene::Scene { model: p.model, tex: p.tex, tex_path: None, notes: vec![] };
            finish(&s2, &input, &out, "hd")
        }
        Cmd::Paint { input, out, mats, mat_set, repack, ao, list } => {
            if list {
                println!("Mit Relief und Licht (mit --repack 8 bis 12 am schönsten):");
                for (n, d) in blockforge::relief::PRESETS {
                    println!("  {n:<9} {d}");
                }
                println!("  dazu möglich: :gravur :rand :lamellen :glatt und eine zweite Farbe :rand#d9a441\n\nEinfache Muster:");
                for (n, d) in blockforge::material::PRESETS {
                    println!("  {n:<9} {d}");
                }
                println!("\nRegel: auswahl=material[:#farbe][:zellgrösse], z. B. --mat \"body=scales\" --mat \"*horn*=horn:#d65a0f\" --mat \"bauch*@front=plates\"");
                return Ok(ExitCode::SUCCESS);
            }
            let mats = match &mat_set {
                Some(s) => blockforge::addon::find("Materialsatz", s, |a| &a.materials)?.1.into_iter().chain(mats).collect(),
                None => mats,
            };
            anyhow::ensure!(!mats.is_empty(), "mindestens eine --mat Regel angeben (Liste: blockforge paint --list x)");
            let mut rules: Vec<_> = mats.iter().map(|r| blockforge::material::parse_rule(r).map_err(anyhow::Error::msg)).collect::<anyhow::Result<_>>()?;
            let mut sc = scene::load(&input, out.texture.as_deref(), None)?;
            if let Some(d) = repack {
                let p = blockforge::repack::repack(&sc.model, &sc.tex, &blockforge::repack::RepackOpts { density: d, ..Default::default() })?;
                println!("umgepackt: {} Flächen, Atlas {}x{}", p.faces, p.tex.w, p.tex.h);
                sc.model = p.model;
                sc.tex = p.tex;
            }
            let missing = blockforge::material::resolve(&sc.model, &mut rules);
            // sets are written for many models, so only rules given by hand must fit
            if mat_set.is_none() && !missing.is_empty() {
                let names: Vec<String> = sc.model.bones.iter().flat_map(|b| b.cubes.iter().map(move |c| format!("{}.{}", b.name, c.name))).take(12).collect();
                anyhow::bail!("Regel trifft keinen Würfel: {}. Im Modell gibt es z. B. {}", missing.join(", "), names.join(", "));
            }
            let n = blockforge::material::paint(&sc.model, &mut sc.tex, &rules);
            println!("{n} Flächen bemalt");
            if let Some(st) = ao {
                let r = blockforge::bake::ambient_occlusion(&sc.model, &mut sc.tex, &blockforge::bake::AoOpts { strength: st, ..Default::default() });
                println!("AO: {} Texel", r.texels);
            }
            finish(&sc, &input, &out, "paint")
        }
        Cmd::Merge { inputs, out, cut } => {
            anyhow::ensure!(!inputs.is_empty(), "Basis und Teile angeben");
            let cuts: Vec<[f64; 6]> = cut
                .iter()
                .map(|c| {
                    let v: Vec<f64> = c.split(',').map(|x| x.trim().parse::<f64>()).collect::<Result<_, _>>().map_err(|_| anyhow::anyhow!("--cut «{c}»: Zahlen erwartet"))?;
                    anyhow::ensure!(v.len() == 6, "--cut «{c}»: genau sechs Zahlen x0,y0,z0,x1,y1,z1");
                    Ok([v[0], v[1], v[2], v[3], v[4], v[5]])
                })
                .collect::<anyhow::Result<_>>()?;
            let mut parts = Vec::new();
            for p in &inputs {
                let sc = scene::load(p, None, None)?;
                let name = sc.model.name.clone();
                parts.push(blockforge::merge::Part { name, scene: sc });
            }
            let first = parts[0].name.clone();
            let name = out.name.clone().unwrap_or_else(|| format!("{first}_merged"));
            let r = blockforge::merge::merge(parts, &cuts, &name)?;
            for l in &r.log {
                println!("{l}");
            }
            finish(&r.scene, &inputs[0], &out, "merged")
        }
        Cmd::Pack { input, assets, modid, id, target, no_pow2 } => {
            let sc = scene::load(&input, None, None)?;
            let id = id.unwrap_or_else(|| sc.model.name.clone());
            let r = blockforge::pack::pack(&sc, &blockforge::pack::PackOpts { assets, modid, id, gl5: matches!(target, Target::Gl5), pow2: !no_pow2 })?;
            for p in &r.written {
                println!("geschrieben: {}", p.display());
            }
            println!("{}", r.summary);
            if r.problems.is_empty() {
                println!("Prüfung ok");
                Ok(ExitCode::SUCCESS)
            } else {
                for p in &r.problems {
                    println!("FEHLER {p}");
                }
                Ok(ExitCode::from(1))
            }
        }
        Cmd::Gltf { input, out, fps, texture: t } => {
            let sc = scene::load(&input, t.as_deref(), None)?;
            let bytes = blockforge::export::gltf::to_glb(&sc.model, &sc.tex, fps)?;
            let path = out.unwrap_or_else(|| base_dir(&input).join(format!("{}.glb", sc.model.name)));
            blockforge::sandbox::write(&path, bytes)?;
            println!("geschrieben: {} ({} Animationen)", path.display(), sc.model.animations.len());
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Obj { input, out, texture: t } => {
            let sc = scene::load(&input, t.as_deref(), None)?;
            let path = out.unwrap_or_else(|| base_dir(&input).join(format!("{}.obj", sc.model.name)));
            let stem = path.file_stem().and_then(|x| x.to_str()).unwrap_or("model").to_string();
            let (obj, mtl) = blockforge::export::gltf::to_obj(&sc.model, &format!("{stem}.mtl"), &format!("{stem}.png"));
            write_file(&path, &obj)?;
            write_file(&path.with_extension("mtl"), &mtl)?;
            sc.tex.write_png(&path.with_extension("png"))?;
            println!("geschrieben: {}", path.with_extension("png").display());
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Compare { input, reference, view, tol, bg_tol, scale, out, anim: anim_name, time, json, texture: t } => {
            let sc = scene::load(&input, t.as_deref(), None)?;
            let pose = pose_from(&sc.model, anim_name.as_deref(), time, &[])?;
            let refimg = texture::Texture::load_png(&reference)?;
            let mut results = Vec::new();
            for v in &view {
                let (v, flip) = split_flip(v);
                let (name, crop) = split_crop(v, &refimg)?;
                let (refimg, crop) = cut_flip(&refimg, crop, flip)?;
                let cam = studio::Camera::parse(&name).ok_or_else(|| anyhow::anyhow!("Ansicht «{name}» unbekannt"))?;
                results.push(blockforge::compare::compare(&sc.model, Some(&sc.tex), &pose, &name, &cam, &refimg, crop, bg_tol, tol, scale)?);
            }
            let imgs: Vec<&render::Image> = results.iter().map(|r| &r.diff).collect();
            let path = out.unwrap_or_else(|| base_dir(&input).join(format!("{}_diff.png", sc.model.name)));
            render::write_png(&blockforge::compare::side_by_side(&imgs), &path)?;
            if json {
                let list: Vec<serde_json::Value> = results.iter().map(|r| serde_json::json!({
                    "view": r.view, "iou": r.iou, "iou_tol": r.iou_tol, "missing_px": r.missing, "extra_px": r.extra,
                    "color_diff": r.color_diff, "px_per_model_px": r.scale
                })).collect();
                println!("{}", serde_json::to_string_pretty(&serde_json::json!({"views": list, "diff": path}))?);
            } else {
                for r in &results {
                    println!(
                        "{:<10} IoU {:.3}  mit {tol} px Toleranz {:.3}  fehlt {} px, zu viel {} px{}  ({:.2} Bildpx/Modellpx)",
                        r.view, r.iou, r.iou_tol, r.missing, r.extra,
                        r.color_diff.map(|c| format!(", Farbabweichung {c:.0}")).unwrap_or_default(), r.scale
                    );
                }
                println!("Differenzbild: {} (grau = beide, blau = fehlt im Modell, rot = zu viel)", path.display());
            }
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Carve { views, out, height, cell, bg_tol, slack } => {
            let mut vs = Vec::new();
            for v in &views {
                let (name, file) = v.split_once('=').ok_or_else(|| anyhow::anyhow!("«{v}»: erwartet ansicht=bild.png[@x,y,b,h]"))?;
                let (file, flip) = split_flip(file);
                let (file, crop_s) = match file.split_once('@') {
                    Some((f, c)) => (f, Some(c)),
                    None => (file, None),
                };
                let img = texture::Texture::load_png(Path::new(file))?;
                let crop = match crop_s {
                    Some(c) => parse_crop(c, &img)?,
                    None => (0, 0, img.w, img.h),
                };
                let (img, crop) = cut_flip(&img, crop, flip)?;
                let cam = studio::Camera::parse(name).ok_or_else(|| anyhow::anyhow!("Ansicht «{name}» unbekannt (front, back, side, left, top, bottom)"))?;
                vs.push(blockforge::voxel::View { name: if name == "right" { "side".into() } else { name.to_string() }, cam, img, crop });
            }
            let name = out.name.clone().unwrap_or_else(|| "carved".into());
            let (m, t, log) = blockforge::voxel::carve(&vs, &blockforge::voxel::CarveOpts { height, cell, bg_tol, slack }, &name)?;
            for l in &log {
                println!("{l}");
            }
            let sc = scene::Scene { model: m, tex: t, tex_path: None, notes: vec![] };
            let dir = out.out.clone().unwrap_or_else(|| PathBuf::from("."));
            save_out(&sc, &dir, &name, out.bf)
        }
        Cmd::Vox { input, out, cell } => {
            let g = blockforge::voxel::read_vox(&blockforge::sandbox::read(&input)?, cell)?;
            let stem = input.file_stem().and_then(|x| x.to_str()).unwrap_or("vox").to_string();
            let name = out.name.clone().unwrap_or(stem);
            let col = |x: usize, y: usize, z: usize, _n: [i64; 3]| g.color[g.idx(x, y, z)];
            let (m, t) = blockforge::voxel::to_model(&g, &name, &col);
            println!("{} Voxel -> {} Würfel, Textur {}x{}", g.count(), m.bones[0].cubes.len(), t.w, t.h);
            let sc = scene::Scene { model: m, tex: t, tex_path: None, notes: vec![] };
            let dir = out.out.clone().unwrap_or_else(|| base_dir(&input).to_path_buf());
            save_out(&sc, &dir, &name, out.bf)
        }
        Cmd::Mesh { input, out, height, cell, colors, blocks, only, front_minus_z, hollow } => {
            let mesh = blockforge::mesh::load(&input)?;
            mesh.notes.iter().for_each(|n| eprintln!("Hinweis: {n}"));
            let mut g = mesh.voxels(height, if blocks.is_some() { 1.0 } else { cell }, !front_minus_z, hollow)?;
            blockforge::mesh::calm(&mut g, colors);
            let name = out.name.clone().unwrap_or_else(|| input.file_stem().and_then(|x| x.to_str()).unwrap_or("netz").to_string());
            if let Some(f) = blocks {
                let only: Vec<String> = only.iter().flat_map(|o| o.split(',')).map(|b| b.trim().trim_start_matches("minecraft:").to_string()).collect();
                if let Some(b) = only.iter().find(|b| !blockforge::blocks::known(b)) {
                    anyhow::bail!("Block «{b}» gibt es nicht");
                }
                let mut p = blockforge::plan::Plan::new(&name, [g.nx, g.ny, g.nz], 0)?;
                let mut seen = std::collections::HashMap::new();
                for z in 0..g.nz {
                    for y in 0..g.ny {
                        for x in 0..g.nx {
                            let i = g.idx(x, y, z);
                            if g.fill[i] {
                                let c = [g.color[i][0], g.color[i][1], g.color[i][2]];
                                let b = *seen.entry(c).or_insert_with(|| blockforge::blocks::nearest(c, &only));
                                let id = p.id(b)?;
                                p.set(x as i64, y as i64, z as i64, id);
                            }
                        }
                    }
                }
                blockforge::plan::save(&p, &f)?;
                println!("{} Dreiecke -> {}x{}x{}, {} Blöcke: {}", mesh.tris.len(), g.nx, g.ny, g.nz, p.count(), p.stats().iter().map(|s| s.0.as_str()).collect::<Vec<_>>().join(", "));
                println!("geschrieben: {}", f.display());
                return Ok(ExitCode::SUCCESS);
            }
            let col = |x: usize, y: usize, z: usize, _n: [i64; 3]| g.color[g.idx(x, y, z)];
            let (m, t) = blockforge::voxel::to_model(&g, &name, &col);
            println!("{} Dreiecke -> {} Voxel -> {} Würfel, Textur {}x{}", mesh.tris.len(), g.count(), m.bones[0].cubes.len(), t.w, t.h);
            let sc = scene::Scene { model: m, tex: t, tex_path: None, notes: vec![] };
            let dir = out.out.clone().unwrap_or_else(|| base_dir(&input).to_path_buf());
            save_out(&sc, &dir, &name, out.bf)
        }
        Cmd::Anim { action, input, out, clip, from_left, offset, fps, tol, factor, length, amp, body } => {
            let mut sc = scene::load(&input, out.texture.as_deref(), None)?;
            anyhow::ensure!(factor.is_finite() && factor > 0.0, "--factor muss grösser als 0 sein");
            anyhow::ensure!(length.is_finite() && (0.05..=600.0).contains(&length), "--length: 0.05 bis 600 Sekunden");
            anyhow::ensure!((1.0..=240.0).contains(&fps), "--fps: 1 bis 240");
            anyhow::ensure!(tol.is_finite() && tol >= 0.0, "--tol darf nicht negativ sein");
            if let Some(c) = clip.as_deref().filter(|_| action != "gen") {
                anyhow::ensure!(sc.model.animations.iter().any(|a| a.name == c), "Animation «{c}» gibt es nicht");
            }
            let n = match action.as_str() {
                "mirror" => blockforge::animtools::mirror(&mut sc.model, clip.as_deref(), !from_left, offset),
                "bake" => blockforge::animtools::bake(&mut sc.model, clip.as_deref(), fps),
                "simplify" => {
                    let (before, after) = blockforge::animtools::simplify(&mut sc.model, clip.as_deref(), tol);
                    println!("{before} Schlüsselbilder -> {after}");
                    before - after
                }
                "speed" => blockforge::animtools::speed(&mut sc.model, clip.as_deref(), factor),
                "gen" => {
                    let kind = clip.clone().ok_or_else(|| anyhow::anyhow!("gen braucht --clip idle, walk, fly, attack, roar, hurt oder death"))?;
                    blockforge::animtools::generate(&mut sc.model, &kind, length, amp)?
                }
                "walk" => {
                    let name = clip.clone().unwrap_or_else(|| "walk".into());
                    let g = blockforge::gait::walk(&mut sc.model, &name, length, amp)?;
                    println!("{name}: {} Beine ({} mit Knie), Füsse stehen fest (Abweichung höchstens {:.2} px)", g.legs, g.jointed, g.slip);
                    println!("Passendes Tempo: {:.2} Blöcke pro Sekunde ({:.3} pro Tick). Läuft das Tier im Spiel anders, die Animation mit (Tempo im Spiel / {:.2}) abspielen.", g.speed, g.speed / 20.0, g.speed);
                    1
                }
                "ground" => {
                    let mode = if body { blockforge::modeltools::GroundMode::Body } else { blockforge::modeltools::GroundMode::Legs };
                    let r = blockforge::modeltools::ground_clips(&mut sc.model, clip.as_deref(), mode)?;
                    for (n, a, b) in &r {
                        println!("{n}: {}", if a == b { "steht schon richtig".to_string() } else { format!("{:.2} px im Boden -> {:.2}", -a, -b) });
                        if *b < -0.1 {
                            eprintln!("Hinweis: {n}: etwas anderes als ein Bein steckt noch im Boden (--body hebt das ganze Tier)");
                        }
                    }
                    r.iter().filter(|x| x.1 != x.2).count()
                }
                o => anyhow::bail!("Aktion «{o}» unbekannt (mirror, bake, simplify, speed, gen, walk, ground)"),
            };
            if action != "simplify" {
                println!("{action}: {n} Spuren/Clips geändert");
            }
            finish(&sc, &input, &out, "anim")
        }
        Cmd::Spec { topic } => {
            let t = match &topic {
                None => blockforge::spec::core(),
                Some(t) => blockforge::spec::topic(t).ok_or_else(|| anyhow::anyhow!("Kapitel «{t}» gibt es nicht: {}, alles", blockforge::spec::TOPICS.iter().map(|t| t.0).collect::<Vec<_>>().join(", ")))?,
            };
            print!("{t}");
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Java { input, out, id, item, assets, modid, texture: t } => {
            let sc = scene::load(&input, t.as_deref(), None)?;
            let kind = if item { "item" } else { "block" };
            let name = sc.model.name.clone();
            let (json_path, png_path, tex_id) = match (&assets, &modid) {
                (Some(a), Some(mid)) => (
                    a.join("assets").join(mid).join("models").join(kind).join(format!("{name}.json")),
                    a.join("assets").join(mid).join("textures").join(kind).join(format!("{name}.png")),
                    format!("{mid}:{kind}/{name}"),
                ),
                (Some(_), None) => anyhow::bail!("--assets braucht --modid"),
                _ => {
                    let j = out.clone().unwrap_or_else(|| base_dir(&input).join(format!("{name}.json")));
                    let p = j.with_extension("png");
                    (j, p, id.clone().unwrap_or_else(|| format!("minecraft:{kind}/{name}")))
                }
            };
            let tex_id = id.unwrap_or(tex_id);
            let (v, notes) = blockforge::foreign::to_java(&sc.model, &tex_id, item);
            if let Some(d) = json_path.parent() {
                blockforge::sandbox::create_dir_all(d)?;
            }
            if let Some(d) = png_path.parent() {
                blockforge::sandbox::create_dir_all(d)?;
            }
            write_file(&json_path, &(serde_json::to_string_pretty(&v)? + "\n"))?;
            sc.tex.write_png(&png_path)?;
            for n in &notes {
                eprintln!("Hinweis: {n}");
            }
            println!("geschrieben: {}", png_path.display());
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Convert { input, output, texture: t } => {
            let sc = scene::load(&input, t.as_deref(), None)?;
            for n in &sc.notes {
                eprintln!("Hinweis: {n}");
            }
            let o = output.to_string_lossy().to_lowercase();
            let dir = base_dir(&output).to_path_buf();
            blockforge::sandbox::create_dir_all(&dir)?;
            let stem = output.file_name().and_then(|f| f.to_str()).unwrap_or("modell").split('.').next().unwrap_or("modell").to_string();
            if o.ends_with(".geo.json") {
                return save_out(&sc, &dir, &stem, false);
            } else if o.ends_with(".bbmodel") {
                let v = blockforge::export::bbmodel::to_json(&sc.model, &sc.tex)?;
                write_file(&output, &serde_json::to_string(&v)?)?;
            } else if o.ends_with(".glb") {
                blockforge::sandbox::write(&output, blockforge::export::gltf::to_glb(&sc.model, &sc.tex, 24.0)?)?;
            } else if o.ends_with(".obj") {
                let (obj, mtl) = blockforge::export::gltf::to_obj(&sc.model, &format!("{stem}.mtl"), &format!("{stem}.png"));
                write_file(&output, &obj)?;
                write_file(&output.with_extension("mtl"), &mtl)?;
                sc.tex.write_png(&output.with_extension("png"))?;
            } else if o.ends_with(".bf") {
                let mut m = sc.model.clone();
                m.name = stem.clone();
                sc.tex.write_png(&dir.join(format!("{stem}.png")))?;
                write_file(&output, &blockforge::import::to_bf(&m, Some(&format!("{stem}.png")), &sc.notes)?)?;
            } else if o.ends_with(".json") {
                let (v, notes) = blockforge::foreign::to_java(&sc.model, &format!("minecraft:block/{stem}"), false);
                for n in &notes {
                    eprintln!("Hinweis: {n}");
                }
                write_file(&output, &(serde_json::to_string_pretty(&v)? + "\n"))?;
                sc.tex.write_png(&output.with_extension("png"))?;
            } else if o.ends_with(".html") {
                write_file(&output, &web::static_page(&sc.model, &validate::check(&sc.model), Some(&sc.tex)))?;
            } else if o.ends_with(".png") {
                let img = studio::render(&sc.model, &render::Pose::new(), &studio::Camera::named("iso").unwrap(), 512, 512, Some(&sc.tex), &studio::Opts::default());
                blockforge::sandbox::write(&output, render::encode_png(&img)?)?;
            } else {
                anyhow::bail!("Endung von {} unbekannt: .geo.json .bbmodel .glb .obj .bf .json .html .png", output.display());
            }
            if o.ends_with(".glb") || o.ends_with(".png") {
                println!("geschrieben: {}", output.display());
            }
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Edit { input, out, mv, scale, rename, delete, parent, rotate, ground } => {
            use blockforge::edit;
            let mut sc = scene::load(&input, out.texture.as_deref(), None)?;
            let pair = |s: &str| -> anyhow::Result<(String, String)> {
                s.split_once('=').map(|(a, b)| (a.trim().to_string(), b.trim().to_string())).ok_or_else(|| anyhow::anyhow!("«{s}»: erwartet a=b"))
            };
            for r in &rename {
                let (a, b) = pair(r)?;
                edit::rename_bone(&mut sc.model, &a, &b)?;
                println!("umbenannt: {a} -> {b}");
            }
            for d in &delete {
                let gone = edit::delete_bone(&mut sc.model, d)?;
                println!("gelöscht: {}", gone.join(", "));
            }
            for p in &parent {
                let (a, b) = pair(p)?;
                edit::reparent(&mut sc.model, &a, (!b.is_empty()).then_some(b.as_str()))?;
                println!("Eltern: {a} -> {}", if b.is_empty() { "(oberste Ebene)" } else { &b });
            }
            for r in &rotate {
                let (a, b) = pair(r)?;
                let v = parse_vec3(&b).ok_or_else(|| anyhow::anyhow!("--rotate {r}: erwartet bone=x,y,z"))?;
                edit::set_rotation(&mut sc.model, &a, v)?;
            }
            if let Some(k) = scale {
                anyhow::ensure!(k > 0.0, "--scale muss grösser als 0 sein");
                edit::scale(&mut sc.model, k, [0.0; 3]);
                println!("skaliert: x{k}");
            }
            if let Some(d) = mv {
                let v = parse_vec3(&d).ok_or_else(|| anyhow::anyhow!("--move: erwartet dx,dy,dz"))?;
                edit::translate(&mut sc.model, v);
            }
            if ground {
                let d = edit::ground(&mut sc.model);
                println!("auf den Boden: verschoben um {:.2},{:.2},{:.2}", d[0], d[1], d[2]);
            }
            let diags = validate::check(&sc.model);
            let errors = diags.iter().filter(|d| d.level == validate::Level::Error).count();
            println!("Prüfung: {errors} Fehler, {} Warnungen", diags.len() - errors);
            finish(&sc, &input, &out, "edit")
        }
        Cmd::Optimize { input, out } => {
            let mut sc = scene::load(&input, out.texture.as_deref(), None)?;
            let before: usize = sc.model.bones.iter().map(|b| b.cubes.len()).sum();
            let r = blockforge::edit::optimize(&mut sc.model, &sc.tex);
            println!("{} von {before} Würfeln entfernt, {} verdeckte Flächen entfernt", r.cubes_removed, r.faces_removed);
            finish(&sc, &input, &out, "opt")
        }
        Cmd::Tex { input, out, hue, sat, bright, tint, tint_amount, glow_too, resize, ramp, near, range, colors, list } => {
            let mut sc = scene::load(&input, out.texture.as_deref(), None)?;
            if list {
                let p = blockforge::modeltools::palette(&sc.tex);
                let all: usize = p.iter().map(|x| x.1).sum();
                println!("{} Farben", p.len());
                p.iter().take(24).for_each(|(c, n)| println!("#{:02x}{:02x}{:02x} {:5.1} %", c[0], c[1], c[2], *n as f64 * 100.0 / all as f64));
                return Ok(ExitCode::SUCCESS);
            }
            let tint = match tint {
                Some(t) => {
                    let h = t.trim_start_matches('#');
                    anyhow::ensure!(h.len() == 6, "--tint: erwartet #rrggbb");
                    let b = |i: usize| u8::from_str_radix(&h[i..i + 2], 16);
                    Some([b(0)?, b(2)?, b(4)?])
                }
                None => None,
            };
            let o = blockforge::edit::ColorOpts { hue, saturation: sat, brightness: bright, tint, tint_amount, keep_glow: !glow_too };
            let changed = hue != 0.0 || sat != 1.0 || bright != 1.0 || tint.is_some();
            if changed {
                let n = blockforge::edit::recolor(&mut sc.tex, &o);
                println!("{n} Texel umgefärbt");
            }
            if let Some(r) = ramp {
                let list = if r.contains('#') { r.split(',').map(blockforge::modeltools::hex).collect::<anyhow::Result<Vec<_>>>()? } else { blockforge::addon::find("Farbreihe", &r, |a| &a.palettes)?.1 };
                let near = near.map(|n| blockforge::modeltools::hex(&n)).transpose()?.map(|c| (c, range));
                println!("{} Texel umgefärbt", blockforge::modeltools::ramp(&mut sc.tex, &list, near, !glow_too));
            }
            if let Some(n) = colors {
                anyhow::ensure!((1..=256).contains(&n), "--colors: 1 bis 256");
                let k = blockforge::modeltools::calm(&mut sc.tex, n);
                println!("{k} Texel auf {n} Farben gebracht");
            }
            if let Some(r) = resize {
                let (w, h) = r.split_once('x').ok_or_else(|| anyhow::anyhow!("--resize: erwartet BxH, z. B. 256x256"))?;
                let (w, h): (u32, u32) = (w.trim().parse()?, h.trim().parse()?);
                anyhow::ensure!(w > 0 && h > 0 && w <= 16384 && h <= 16384, "--resize: 1..16384");
                sc.tex = blockforge::edit::resize(&sc.tex, w, h);
                println!("Textur jetzt {w}x{h}");
            }
            finish(&sc, &input, &out, "tex")
        }
    }
}


fn parse_vec3(s: &str) -> Option<[f64; 3]> {
    let v: Vec<f64> = s.split(',').map(|x| x.trim().parse().ok()).collect::<Option<_>>()?;
    (v.len() == 3).then(|| [v[0], v[1], v[2]])
}

fn parse_crop(c: &str, img: &texture::Texture) -> anyhow::Result<(u32, u32, u32, u32)> {
    let v: Vec<u32> = c.split(',').map(|x| x.trim().parse::<u32>()).collect::<Result<_, _>>().map_err(|_| anyhow::anyhow!("Ausschnitt «{c}»: erwartet x,y,b,h"))?;
    anyhow::ensure!(v.len() == 4, "Ausschnitt «{c}»: genau vier Zahlen x,y,b,h");
    anyhow::ensure!(v[2] > 0 && v[3] > 0 && v[0] + v[2] <= img.w && v[1] + v[3] <= img.h, "Ausschnitt «{c}» liegt nicht im Bild ({}x{})", img.w, img.h);
    Ok((v[0], v[1], v[2], v[3]))
}

/// `…:flipx`, `…:flipy` or `…:rot180` at the end of a view argument.
fn split_flip(v: &str) -> (&str, &str) {
    for f in [":flipx", ":flipy", ":rot180"] {
        if let Some(rest) = v.strip_suffix(f) {
            return (rest, &f[1..]);
        }
    }
    (v, "")
}

/// Cuts the crop out (and flips it), so views from sheets that are drawn the other way round fit.
fn cut_flip(img: &texture::Texture, crop: (u32, u32, u32, u32), flip: &str) -> anyhow::Result<(texture::Texture, (u32, u32, u32, u32))> {
    if flip.is_empty() {
        return Ok((img.clone(), crop));
    }
    let (cx, cy, w, h) = crop;
    let mut t = texture::Texture::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let (sx, sy) = match flip {
                "flipx" => (w - 1 - x, y),
                "flipy" => (x, h - 1 - y),
                _ => (w - 1 - x, h - 1 - y),
            };
            t.set(x as i64, y as i64, img.get((cx + sx) as i64, (cy + sy) as i64));
        }
    }
    Ok((t, (0, 0, w, h)))
}

fn split_crop(v: &str, img: &texture::Texture) -> anyhow::Result<(String, (u32, u32, u32, u32))> {
    match v.split_once('@') {
        Some((n, c)) => Ok((n.to_string(), parse_crop(c, img)?)),
        None => Ok((v.to_string(), (0, 0, img.w, img.h))),
    }
}

/// Pose from an animation time plus explicit `--pose bone=x,y,z` rotations on top.
fn pose_from(m: &Model, anim_name: Option<&str>, time: f64, extra: &[String]) -> anyhow::Result<render::Pose> {
    let mut pose = render::Pose::new();
    if let Some(n) = anim_name {
        let a = m.animations.iter().find(|a| a.name == n).ok_or_else(|| anyhow::anyhow!("Animation «{n}» gibt es nicht"))?;
        pose = anim::pose_at(a, time);
    }
    for (bone, e) in render::parse_pose(extra).map_err(anyhow::Error::msg)? {
        let p = pose.entry(bone).or_default();
        for i in 0..3 {
            p.rot[i] += e.rot[i];
        }
    }
    for name in pose.keys() {
        if m.bone(name).is_none() {
            anyhow::bail!("Pose für unbekannten Bone «{name}»");
        }
    }
    Ok(pose)
}

fn save_out(sc: &scene::Scene, dir: &Path, name: &str, bf: bool) -> anyhow::Result<ExitCode> {
    for p in scene::save(sc, dir, name)? {
        println!("geschrieben: {}", p.display());
    }
    if bf {
        let mut m = sc.model.clone();
        m.name = name.to_string();
        let text = blockforge::import::to_bf(&m, Some(&format!("{name}.png")), &sc.notes)?;
        write_file(&dir.join(format!("{name}.bf")), &text)?;
    }
    Ok(ExitCode::SUCCESS)
}

/// Writes a toolbox result: `-o dir` (default: next to the input), `--name` (default `<model>_<suffix>`).
fn finish(sc: &scene::Scene, input: &Path, out: &OutArgs, suffix: &str) -> anyhow::Result<ExitCode> {
    let dir = out.out.clone().unwrap_or_else(|| base_dir(input).to_path_buf());
    let name = out.name.clone().unwrap_or_else(|| format!("{}_{suffix}", sc.model.name));
    save_out(sc, &dir, &name, out.bf)
}

fn info(m: &Model) {
    println!("Modell {} · Textur {}x{}", m.name, m.tex_w, m.tex_h);
    fn walk(m: &Model, parent: Option<&str>, depth: usize) {
        for b in m.bones.iter().filter(|b| b.parent.as_deref() == parent) {
            println!("{}{}  pivot {:?}", "  ".repeat(depth), b.name, b.pivot);
            for c in &b.cubes {
                println!("{}  · {}  from {:?} size {:?} uv {:?}", "  ".repeat(depth), c.name, c.from, c.size, c.uv);
            }
            walk(m, Some(&b.name), depth + 1);
        }
    }
    walk(m, None, 0);
    let used: u32 = m
        .bones
        .iter()
        .flat_map(|b| &b.cubes)
        .map(|c| {
            let (w, h) = c.box_uv_footprint();
            w * h
        })
        .sum();
    let total = m.tex_w * m.tex_h;
    println!("Texturbelegung ca. {}% ({} von {} Texeln, geteilte UV doppelt gezählt)", used * 100 / total.max(1), used, total);
}
