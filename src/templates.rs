//! Built-in starting points for `blockforge new`.

pub const TEMPLATES: &[(&str, &str, &str)] = &[
    ("biped", "Zweibeiner: Kopf, Rumpf, Arme, Beine – laufen, stehen, winken", include_str!("../templates/biped.bf")),
    ("quadruped", "Vierbeiner: Körper, Kopf, Schwanz, 4 Beine – laufen, stehen", include_str!("../templates/quadruped.bf")),
    ("flyer", "Flieger: Körper, Kopf, Flügel, Schwanz – fliegen, gleiten", include_str!("../templates/flyer.bf")),
    ("spider", "Spinne: Körper, Kopf, 8 Beine – laufen, stehen", include_str!("../templates/spider.bf")),
    ("slime", "Schleim: Hülle, Kern, Augen – hüpfen, wabern", include_str!("../templates/slime.bf")),
    ("ruestung", "Rüstung an einer Figur zum Anprobieren: Helm, Brust, Arme, Beine, Stiefel, Umhang", include_str!("../templates/ruestung.bf")),
    ("krone", "Krone auf einem Kopf: Band, Zacken, ein Stein", include_str!("../templates/krone.bf")),
    ("haus", "Bauwerk: Fachwerkhaus mit Dach, Kamin, Licht und Einrichtung", include_str!("../templates/haus.bau")),
    ("turm", "Bauwerk: Wachturm auf einem Hügel mit Weg und Wald", include_str!("../examples/wachturm.bau")),
    ("insel", "Bauwerk: schwebende Insel mit Tempel", include_str!("../templates/insel.bau")),
];

/// Template text with the model renamed to `name`.
pub fn instantiate(template: &str, name: &str) -> Option<String> {
    let (_, _, src) = TEMPLATES.iter().find(|t| t.0 == template)?;
    Some(renamed(src, name))
}

/// Same text with the name in the `model` or `plan` line replaced.
pub fn renamed(src: &str, name: &str) -> String {
    let mut out = String::new();
    let mut done = false;
    for line in src.lines() {
        let kw = line.split_whitespace().next().unwrap_or("");
        if !done && (kw == "model" || kw == "plan") {
            let rest: Vec<&str> = line.split_whitespace().skip(2).collect();
            out.push_str(format!("{kw} {name} {}", rest.join(" ")).trim_end());
            done = true;
        } else {
            out.push_str(line);
        }
        out.push('\n');
    }
    out
}

pub fn is_bau(src: &str) -> bool {
    src.lines().any(|l| l.split_whitespace().next() == Some("plan"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_template_is_clean() {
        for (name, _, _) in TEMPLATES {
            let src = instantiate(name, "probe").unwrap();
            if is_bau(&src) {
                let p = crate::bau::compile(&src, std::path::Path::new(".")).unwrap_or_else(|e| panic!("{name}: {e}"));
                assert_eq!(p.name, "probe");
                let d = crate::plancheck::check(&p, &Default::default());
                assert!(d.is_empty(), "{name}: {d:#?}");
                continue;
            }
            let m = crate::compile(&src).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert_eq!(m.name, "probe");
            assert!(!m.animations.is_empty(), "{name} has no animations");
            let d = crate::validate::check(&m);
            assert!(d.is_empty(), "{name}: {d:#?}");
        }
    }
}
