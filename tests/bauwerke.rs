//! The program itself: buildings, terrain, meshes, add-ons and command chains, each in its own folder.

use std::path::PathBuf;
use std::process::{Command, Output};

fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("bf_bauwerke_{}_{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn bf(d: &PathBuf, args: &[&str]) -> (bool, String) {
    let o: Output = Command::new(env!("CARGO_BIN_EXE_blockforge")).args(args).current_dir(d).env("BLOCKFORGE_ROOT", d).output().unwrap();
    (o.status.success(), String::from_utf8_lossy(&o.stdout).into_owned() + &String::from_utf8_lossy(&o.stderr))
}

#[test]
fn building_round_trip() {
    let d = dir("haus");
    assert!(bf(&d, &["new", "haus", "hof"]).0);
    let (ok, out) = bf(&d, &["batch", "-c", "bau check hof.bau", "-c", "bau build hof.bau -o a.nbt -o a.schem", "-c", "bau build a.schem -o b.nbt", "-c", "bau render b.nbt --size 80x60 -o b.png"]);
    assert!(ok, "{out}");
    let info = |f: &str| bf(&d, &["bau", "info", f]).1.lines().skip(1).map(String::from).collect::<Vec<_>>();
    assert_eq!(info("a.nbt"), info("b.nbt"));
    let (ok, out) = bf(&d, &["bau", "build", "hof.bau", "-o", "../aussen.nbt"]);
    assert!(!ok && out.contains("ausserhalb"), "{out}");
}

#[test]
fn mesh_to_cubes_and_blocks() {
    let d = dir("netz");
    std::fs::write(d.join("k.bf"), "model k\nbone b\ncube a size 8 8 8 at 0 0 0 color #a03020\ncube c size 4 4 4 at 0 8 0 color #3050a0\n").unwrap();
    for a in [&["gltf", "k.bf", "-o", "k.glb"][..], &["mesh", "k.glb", "--height", "12", "--cell", "2", "--front-minus-z", "--name", "n"], &["check", "n.geo.json"], &["mesh", "k.glb", "--height", "6", "--blocks", "n.nbt", "--only", "red_wool,blue_wool"], &["mesh", "k.glb", "--height", "6", "--blocks", "eis.nbt", "--only", "magma_block,blue_ice"]] {
        let (ok, out) = bf(&d, a);
        assert!(ok, "{a:?}: {out}");
    }
    let out = bf(&d, &["bau", "info", "n.nbt"]).1;
    assert!(out.contains("red_wool") && out.contains("blue_wool"), "{out}");
    let out = bf(&d, &["bau", "info", "eis.nbt"]).1;
    assert!(out.contains("magma_block") && out.contains("blue_ice"), "{out}");
}

#[test]
fn addons_and_recipes() {
    let d = dir("addon");
    assert!(bf(&d, &["addon", "new", "wald"]).0);
    assert!(bf(&d, &["new", "quadruped", "reh"]).0);
    std::fs::create_dir_all(d.join("addons/wald/parts")).unwrap();
    std::fs::write(d.join("addons/wald/parts/ohr.bf"), "part ohr n x\n  cube o{n} size 1 3 1 at {x} 20 0\nend\n").unwrap();
    std::fs::write(d.join("t.bf"), "model t\nbone b\ninclude wald/ohr\nuse ohr 1 2\nuse ohr 2 -2\n").unwrap();
    assert!(bf(&d, &["info", "t.bf"]).1.contains("o2"));
    let (_, out) = bf(&d, &["addon", "run", "wald/ansehen", "in=reh.bf"]);
    assert!(out.contains("[1/2]"), "{out}");
    let (ok, out) = bf(&d, &["check", "t.bf", "--profile", "wald/mob"]);
    assert!(ok && out.contains("stil-clip"), "{out}");
    let (ok, out) = bf(&d, &["check", "t.bf", "--profile", "wald/gibtsnicht"]);
    assert!(!ok && out.contains("umr/mob"), "{out}");
    // a chain stops at the first failure
    let (ok, out) = bf(&d, &["batch", "-c", "check fehlt.bf", "-c", "info t.bf"]);
    assert!(!ok && !out.contains("[2/2]"), "{out}");
}

#[test]
fn terrain_files() {
    let d = dir("land");
    let (ok, out) = bf(&d, &["terrain", "alpine", "--size", "40x50x40", "-o", "a.nbt", "-o", "a.png", "-o", "a.r16"]);
    assert!(ok, "{out}");
    assert_eq!(std::fs::metadata(d.join("a.r16")).unwrap().len(), 40 * 40 * 2);
    assert!(bf(&d, &["bau", "check", "a.nbt"]).0);
}

#[test]
fn armour_is_painted_shown_and_shipped_without_the_figure() {
    let d = dir("ruestung");
    for t in ["ruestung", "krone"] {
        assert!(bf(&d, &["new", t, t]).0);
        let (ok, out) = bf(&d, &["addon", "run", "minecraft/ruestung", &format!("in={t}.bf"), &format!("name={t}"), "out=fertig", "dichte=4"]);
        assert!(ok, "{out}");
        let geo = std::fs::read_to_string(d.join(format!("fertig/{t}.geo.json"))).unwrap();
        assert!(geo.contains("armorHead") && !geo.contains("figur"), "{t}");
        assert!(d.join(format!("fertig/{t}_bild.png")).exists());
    }
    // a rule that fits nothing is an error with the real names, a bare cube name is understood
    let (ok, out) = bf(&d, &["paint", "krone.bf", "--mat", "helmm=steel", "-o", "x"]);
    assert!(!ok && out.contains("helmm") && out.contains("figur_kopf.kopf"), "{out}");
    let (ok, out) = bf(&d, &["paint", "krone.bf", "--mat", "gold_band=gold:gravur:rand#884422", "-o", "x"]);
    assert!(ok && out.contains("6 Flächen bemalt"), "{out}");
}

#[test]
fn walk_command_reports_its_speed() {
    let d = dir("gang");
    assert!(bf(&d, &["new", "quadruped", "wolf"]).0);
    let (ok, out) = bf(&d, &["anim", "walk", "wolf.bf", "-o", "g", "--name", "wolf"]);
    assert!(ok && out.contains("4 Beine") && out.contains("Blöcke pro Sekunde"), "{out}");
    let (ok, out) = bf(&d, &["check", "g/wolf.geo.json"]);
    assert!(ok && out.contains("0 Fehler, 0 Warnungen"), "{out}");
}
