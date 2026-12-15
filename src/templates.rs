//! Built-in starting points for `blockforge new`.

pub const TEMPLATES: &[(&str, &str, &str)] = &[
    ("biped", "Zweibeiner: Kopf, Rumpf, Arme, Beine – laufen, stehen, winken", include_str!("../templates/biped.bf")),
    ("quadruped", "Vierbeiner: Körper, Kopf, Schwanz, 4 Beine – laufen, stehen", include_str!("../templates/quadruped.bf")),
    ("flyer", "Flieger: Körper, Kopf, Flügel, Schwanz – fliegen, gleiten", include_str!("../templates/flyer.bf")),
    ("spider", "Spinne: Körper, Kopf, 8 Beine – laufen, stehen", include_str!("../templates/spider.bf")),
    ("slime", "Schleim: Hülle, Kern, Augen – hüpfen, wabern", include_str!("../templates/slime.bf")),
];

/// Template text with the model renamed to `name`.
pub fn instantiate(template: &str, name: &str) -> Option<String> {
    let (_, _, src) = TEMPLATES.iter().find(|t| t.0 == template)?;
    let mut out = String::new();
    for line in src.lines() {
        if line.trim_start().starts_with("model ") {
            out.push_str(&format!("model {name}"));
        } else {
            out.push_str(line);
        }
        out.push('\n');
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_template_is_clean() {
        for (name, _, _) in TEMPLATES {
            let src = instantiate(name, "probe").unwrap();
            let m = crate::compile(&src).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert_eq!(m.name, "probe");
            assert!(!m.animations.is_empty(), "{name} has no animations");
            let d = crate::validate::check(&m);
            assert!(d.is_empty(), "{name}: {d:#?}");
        }
    }
}
