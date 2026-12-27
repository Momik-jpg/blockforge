//! Relief materials: every material is a small height field (chamfers, seams, strands, grain, scratches)
//! that is lit from the upper left. Steel, leather, fur, wood and stone therefore differ in structure,
//! not only in colour. Units are model pixels, so a pattern keeps its size at every texture density;
//! details finer than one texel fade out instead of turning into noise.

use crate::noise::{fbm2, hash, noise2};

pub type Tone = [f64; 3];

pub const PRESETS: [(&str, &str); 13] = [
    ("steel", "Stahl: Fase, Glanzbänder, feine Kratzer; grosse Flächen mit Rahmen, lange mit Lamellen"),
    ("gold", "Gold: warm, satte Schatten, klare Glanzkante"),
    ("bronze", "Bronze mit Grünspan in den Vertiefungen"),
    ("hide", "Leder: Narbung, Falten, Naht mit einzelnen Stichen"),
    ("pelt", "Fell: Büschel in Lagen, unten spitz, jede Strähne eigen"),
    ("timber", "Holz: Bretter, Maserung, Astlöcher nur auf grossen Flächen, Jahresringe an den Enden"),
    ("rock", "Stein: gebrochene Flächen, Risse, abgestossene Kanten"),
    ("ashlar", "Mauerwerk: behauene Quader mit Fugen (Zellgrösse = Steinhöhe)"),
    ("velvet", "Stoff: weiche Falten, feines Gewebe, Saum"),
    ("crystal", "Kristall: Facetten mit hellen Graten, innen dunkel, oben klar"),
    ("bone", "Knochen: Längsrillen, dunkle Poren, heller Grat"),
    ("mail", "Schuppenpanzer: runde Schuppen in Lagen (Zellgrösse = Schuppe)"),
    ("jelly", "Schleim: weicher Verlauf, Blasen, Glanzpunkt oben links"),
];

pub fn is(preset: &str) -> bool {
    PRESETS.iter().any(|p| p.0 == preset)
}

/// Seven tones, dark to light. Shadows lean cool, lights warm (cold metals the other way round).
pub fn default_ramp(preset: &str) -> [&'static str; 7] {
    match preset {
        "steel" => ["#1b2029", "#323a47", "#4d5868", "#6f7c8d", "#94a1b0", "#bcc6cf", "#e4e9ea"],
        "gold" => ["#4a2307", "#7d4310", "#ad6a17", "#d49324", "#efb93c", "#fbd966", "#fff2b0"],
        "bronze" => ["#2a160e", "#4a2a18", "#704324", "#965f31", "#b98045", "#d6a566", "#efcf98"],
        "hide" => ["#1d100b", "#331d12", "#4d2e1c", "#694127", "#865836", "#a5744a", "#c49666"],
        "pelt" => ["#2b2422", "#4a4039", "#6d6055", "#918273", "#b3a594", "#d2c7b7", "#eee7da"],
        "timber" => ["#24150b", "#3e2613", "#5b3a1e", "#79502b", "#97693b", "#b58650", "#d0a56c"],
        "rock" | "ashlar" => ["#25262c", "#3c3e45", "#56585e", "#717277", "#8d8d90", "#a9a8a7", "#c8c5bf"],
        "velvet" => ["#1f0713", "#3a0d1e", "#5a1428", "#7d1f33", "#a03040", "#c04c54", "#db7672"],
        "crystal" => ["#1c0b45", "#3a1a7a", "#5c30ae", "#8450d8", "#ab7df0", "#d2b3fb", "#f8f0ff"],
        "bone" => ["#3d3023", "#665541", "#8f7c61", "#b5a383", "#d3c4a4", "#e9dfc4", "#faf6e6"],
        "mail" => ["#0d2427", "#16403f", "#21605a", "#328476", "#50a68f", "#82c6a9", "#bfe5c8"],
        _ => ["#0e3a1c", "#17602b", "#23873a", "#3cae4b", "#68cd66", "#9fe58f", "#dcfacb"],
    }
}

/// Seven tones around one colour (which becomes the middle tone).
pub fn ramp_from(base: Tone, cold: bool) -> [Tone; 7] {
    let k = [0.24, 0.44, 0.70, 1.0, 1.24, 1.52, 1.82];
    let w = if cold { -1.0 } else { 1.0 };
    std::array::from_fn(|i| {
        let d = i as f64 - 3.0;
        std::array::from_fn(|c| {
            let v = if k[i] <= 1.0 { base[c] * k[i] } else { base[c] + (255.0 - base[c]) * (k[i] - 1.0) * 0.92 };
            let hue = [4.0, 1.0, -5.0][c] * d.abs().min(2.0) * d.signum() * w;
            (v + hue * 0.8).clamp(0.0, 255.0)
        })
    })
}

/// How large faces are worked: chosen by proportion, or forced in the rule.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Work {
    #[default]
    Auto,
    /// only the chamfer
    Plain,
    /// raised border
    Frame,
    /// overlapping strips across the length
    Strips,
    /// border plus a fine engraved line and a diamond in the middle
    Engraved,
}

impl Work {
    pub fn parse(s: &str) -> Option<Work> {
        Some(match s {
            "glatt" | "plain" => Work::Plain,
            "rand" | "frame" => Work::Frame,
            "lamellen" | "strips" => Work::Strips,
            "gravur" | "engraved" => Work::Engraved,
            _ => return None,
        })
    }
}

/// One face to paint. `x` runs right and `y` down as seen from outside, in model pixels.
pub struct Face<'a> {
    pub preset: &'a str,
    pub w: f64,
    pub h: f64,
    /// pattern offset, so that neighbouring cubes of one bone continue each other
    pub origin: [f64; 2],
    pub dir: [f64; 2],
    /// the long axis of the cube runs along `y` of the face; None = looking at an end
    pub upright: Option<bool>,
    /// normal's y in the rest pose
    pub up: f64,
    pub cell: f64,
    pub work: Work,
    pub seed: i64,
    /// size of one texel in model pixels
    pub texel: f64,
}

pub struct Shade {
    /// 0 = middle tone, -3 .. 3
    pub level: f64,
    /// share of the second colour (border, verdigris) 0..1
    pub second: f64,
}

fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Face<'_> {
    /// 1 when a detail of this size can be seen, 0 when it is finer than about a texel
    fn fine(&self, size: f64) -> f64 {
        smooth(0.8, 1.8, size / self.texel)
    }

    fn metal(&self) -> bool {
        matches!(self.preset, "steel" | "gold" | "bronze")
    }

    fn work(&self) -> Work {
        if self.work != Work::Auto {
            return self.work;
        }
        let (a, b) = (self.w.min(self.h), self.w.max(self.h));
        if !self.metal() || a < 2.4 || self.fine(0.3) < 0.2 {
            Work::Plain
        } else if b / a > 1.75 {
            if self.h > self.w { Work::Strips } else { Work::Plain }
        } else if a >= 5.5 {
            Work::Frame
        } else {
            Work::Plain
        }
    }

    fn edge(&self, x: f64, y: f64) -> f64 {
        x.min(self.w - x).min(y).min(self.h - y)
    }

    fn frame_width(&self) -> f64 {
        (self.w.min(self.h) * 0.13).clamp(0.55, 1.1)
    }

    /// Height in model pixels at a point of the face.
    fn height(&self, x: f64, y: f64) -> f64 {
        let e = self.edge(x, y);
        let small = self.w.min(self.h);
        let (a, b) = (self.origin[0] + x * self.dir[0], self.origin[1] + y * self.dir[1]);
        let sd = self.seed;
        let chamfer = |width: f64, depth: f64| -> f64 { -depth * (1.0 - (e / width.min(small * 0.3)).clamp(0.0, 1.0)) };
        match self.preset {
            "steel" | "gold" | "bronze" => {
                let mut z = chamfer(0.34, 0.24);
                let scratch = {
                    // a few long, thin scratches at an angle
                    let t = a * 0.86 + b * 0.5;
                    let line = (t * 1.1).floor();
                    let along = b * 0.86 - a * 0.5;
                    let on = hash(&[line as i64, sd, 5]) > 0.72 && noise2(along * 0.5, line * 3.7, sd + 9) > 0.25;
                    if on && ((t * 1.1).fract() - 0.5).abs() < 0.06 { -0.035 * self.fine(0.12) } else { 0.0 }
                };
                z += scratch + 0.02 * noise2(a * 0.8, b * 0.8, sd);
                let f = self.frame_width();
                match self.work() {
                    Work::Strips => {
                        let n = (self.h / 2.3).round().max(1.0);
                        let p = (y / self.h * n).fract();
                        z += 0.16 * p - 0.12 * smooth(0.90, 1.0, p); // each strip lies over the next
                        z += 0.07 * (1.0 - ((x - self.w * 0.5).abs() / (self.w * 0.5))); // centre ridge
                    }
                    w @ (Work::Frame | Work::Engraved) => {
                        z -= 0.2 * smooth(f - 0.12, f + 0.12, e);
                        z += 0.1 * smooth(f + 0.1, small * 0.5, e); // the panel is slightly domed
                        let rivet = [x, self.w - x].into_iter().fold(f64::MAX, f64::min).hypot(0.0);
                        let (dx, dy) = (rivet - f * 0.5, y.min(self.h - y) - f * 0.5);
                        z += 0.12 * (1.0 - smooth(0.5, 1.0, dx.hypot(dy) / (f * 0.36))) * self.fine(f * 0.5);
                        if w == Work::Engraved {
                            let g = (e - f - 0.55).abs();
                            z -= 0.08 * (1.0 - smooth(0.05, 0.16, g)) * self.fine(0.2);
                            let (cx, cy) = ((x - self.w * 0.5).abs(), (y - self.h * 0.5).abs());
                            let r = small * 0.17;
                            let d = cx + cy * 0.75;
                            z += 0.16 * (1.0 - d / r).max(0.0) - 0.06 * (1.0 - smooth(0.04, 0.14, (d - r * 1.35).abs()));
                            // four tendrils from the diamond to the corners
                            let k = (cx * self.h - cy * self.w).abs() / self.w.hypot(self.h);
                            let wave = 0.18 * (cx * 2.6).sin();
                            if d > r * 1.35 && e > f + 0.8 {
                                z -= 0.07 * (1.0 - smooth(0.05, 0.16, (k - wave.abs()).abs())) * self.fine(0.2);
                            }
                        }
                    }
                    _ => {
                        // small parts are lightly domed
                        z += 0.09 * smooth(0.0, small * 0.5, e);
                    }
                }
                z
            }
            "hide" => {
                let mut z = chamfer(0.5, 0.2) + 0.16 * fbm2(a * 0.4, b * 0.4, 2, sd);
                z -= 0.018 * (1.0 - smooth(0.0, 0.2, noise2(a * 1.5, b * 1.5, sd + 3).abs())) * self.fine(0.3); // grain
                if small > 2.6 {
                    let d = 0.62;
                    z -= 0.06 * (1.0 - smooth(0.05, 0.2, (e - d).abs()));
                    let run = if (x.min(self.w - x)) < (y.min(self.h - y)) { y } else { x };
                    let st = (run / 0.72).fract();
                    if (e - d).abs() < 0.13 && (0.2..0.72).contains(&st) {
                        z += 0.13 * self.fine(0.25);
                    }
                }
                z
            }
            "pelt" => {
                // three layers of tapering tufts, every layer hangs over the one below it
                let mut top = -0.16;
                for layer in 0..3i64 {
                    let (wid, len) = (1.05, 2.3);
                    let shift = layer as f64 / 3.0;
                    let row = (b / len + shift).floor() as i64;
                    for r0 in 0..2 {
                        let row = row + r0;
                        let off = hash(&[row, layer, sd]);
                        for c0 in -1..=1 {
                            let col = (a / wid + off).floor() as i64 + c0;
                            let r = hash(&[col, row, layer, sd]);
                            let r2 = hash(&[col, row, layer, sd + 1]);
                            let down = (row as f64 + 1.0 - shift) * len - b + (r - 0.5) * 1.1;
                            let reach = len * (0.95 + 0.45 * r2);
                            let p = down / reach;
                            if !(0.0..1.0).contains(&p) {
                                continue;
                            }
                            let mid = (col as f64 + 0.5 - off) * wid + (r - 0.5) * 0.5 + (r2 - 0.5) * 0.9 * p * p;
                            let half = wid * 0.62 * (1.0 - p * p) * (0.8 + 0.4 * r);
                            let q = (a - mid) / half.max(1e-3);
                            if q.abs() > 1.0 {
                                continue;
                            }
                            let strand = 0.05 * (q * 5.0 + r * 9.0).sin() * (1.0 - p) * self.fine(0.3);
                            let z = 0.34 * p - 0.2 * q * q + 0.12 * (r - 0.5) + strand;
                            top = f64::max(top, z);
                        }
                    }
                }
                top
            }
            "timber" => {
                let Some(upright) = self.upright else {
                    // sawn end: rings
                    let (cx, cy) = (x - self.w * 0.46, y - self.h * 0.54);
                    let r = cx.hypot(cy) + 0.18 * noise2(a, b, sd);
                    return chamfer(0.3, 0.15) - 0.07 * (1.0 - smooth(0.0, 0.3, ((r * 1.5).fract() - 0.5).abs())) * self.fine(0.3);
                };
                let (l, q, wq) = if upright { (b, x, self.w) } else { (a, y, self.h) };
                let n = (wq / 3.4).round().max(1.0);
                let board = (q / wq * n).floor();
                let f = (q / wq * n).fract() * wq / n;
                let s = sd + board as i64 * 17;
                let mut bend = 0.35 * noise2(l * 0.22, board * 5.0, s);
                let mut knot = 0.0;
                if wq / n > 2.4 && self.h.max(self.w) > 7.0 && hash(&[s, 3]) > 0.45 {
                    let (kl, kq) = (self.origin[upright as usize] + (0.25 + 0.5 * hash(&[s, 4])) * if upright { self.h * self.dir[1] } else { self.w * self.dir[0] }, wq / n * 0.5);
                    let d = ((l - kl) / 1.5).hypot(f - kq);
                    bend += 0.7 * (-d * d * 1.6).exp() * (f - kq).signum();
                    knot = 0.16 * (1.0 - smooth(0.18, 0.42, d));
                }
                let grain = ((f + bend) * 5.2 + noise2(l * 0.35, f * 1.2, s) * 1.6).sin();
                let fibre = noise2(l * 0.7, (f + bend) * 7.0, s + 2);
                let seam = if n > 1.0 { -0.22 * (1.0 - smooth(0.05, 0.22, f.min(wq / n - f))) } else { 0.0 };
                chamfer(0.28, 0.16) + 0.05 * grain * self.fine(0.4) + 0.05 * fibre * self.fine(0.25) + seam - knot
            }
            "rock" => {
                // broken planes: the lowest of a few tilted planes per cell gives sharp, calm facets
                let c = self.cell;
                let (u, v) = (a / c + 0.25 * noise2(a * 0.6, b * 0.6, sd), b / c + 0.25 * noise2(a * 0.6, b * 0.6, sd + 1));
                let (mut d1, mut d2, mut plane) = (9.0, 9.0, 0.0);
                for i in -1..=1 {
                    for j in -1..=1 {
                        let (ci, cj) = (u.floor() as i64 + i, v.floor() as i64 + j);
                        let p = [ci as f64 + hash(&[ci, cj, sd]), cj as f64 + hash(&[ci, cj, sd, 1])];
                        let (dx, dy) = (u - p[0], v - p[1]);
                        let d = dx.hypot(dy);
                        if d < d1 {
                            d2 = d1;
                            d1 = d;
                            plane = 0.17 * c * (dx * (hash(&[ci, cj, sd, 2]) - 0.5) + dy * (hash(&[ci, cj, sd, 3]) - 0.5)) + 0.10 * hash(&[ci, cj, sd, 4]);
                        } else if d < d2 {
                            d2 = d;
                        }
                    }
                }
                let crack = if noise2(a * 0.3, b * 0.3, sd + 7) > -0.05 { 0.16 * (1.0 - smooth(0.0, 0.10, d2 - d1)) } else { 0.0 };
                let chip = 0.35 * noise2(a * 1.1, b * 1.1, sd + 5).max(0.0);
                chamfer(0.3 + chip, 0.22) + plane * 1.6 - crack + 0.045 * fbm2(a * 1.6, b * 1.6, 2, sd + 8) * self.fine(0.4)
            }
            "ashlar" => {
                let hh = self.cell.max(1.0);
                let ww = hh * 2.0;
                let row = (b / hh).floor();
                let off = if row as i64 % 2 == 0 { 0.0 } else { ww * 0.5 };
                let col = ((a + off) / ww).floor();
                let (fx, fy) = ((a + off).rem_euclid(ww), b.rem_euclid(hh));
                let d = fx.min(ww - fx).min(fy).min(hh - fy) + 0.06 * noise2(a * 1.5, b * 1.5, sd);
                let r = hash(&[col as i64, row as i64, sd]);
                0.26 * smooth(0.04, 0.34, d) + 0.08 * r + 0.05 * fbm2(a * 1.1, b * 1.1, 2, sd + col as i64) * self.fine(0.4)
            }
            "velvet" => {
                let folds = if self.up.abs() < 0.7 { 0.26 * (a * 1.25 + 0.9 * noise2(a * 0.25, b * 0.14, sd)).sin() } else { 0.05 * noise2(a * 0.4, b * 0.4, sd) };
                let weave = 0.012 * ((a * 15.7).sin() * (b * 15.7).sin()) * self.fine(0.2);
                let hem = if small > 2.0 && self.up.abs() < 0.7 { 0.12 * (1.0 - smooth(0.4, 0.55, self.h - y)) } else { 0.0 };
                folds + weave + hem + chamfer(0.25, 0.1)
            }
            "crystal" => {
                // ridge along the length, facets fall away from it; the tip is cut at an angle
                let (q, wq, l, wl) = if self.upright.unwrap_or(self.h >= self.w) { (x, self.w, y, self.h) } else { (y, self.h, x, self.w) };
                let ridge = wq * (0.36 + 0.2 * hash(&[sd, 1]));
                let side = if q < ridge { q / ridge } else { (wq - q) / (wq - ridge) };
                let cut = (l / (wl * 0.3 + 0.01) + 0.45 * (q / wq)).min(1.4);
                let low = ((wl - l) / (wl * 0.22 + 0.01) + 0.4 * (1.0 - q / wq)).min(1.4);
                0.32 * wq.min(3.0) * side.min(cut).min(low)
            }
            "bone" => {
                let (q, wq, l) = if self.upright.unwrap_or(true) { (x, self.w, b) } else { (y, self.h, a) };
                let round = -0.5 * (q / wq - 0.45).powi(2) * wq.min(4.0);
                let groove = 0.06 * noise2(q * 2.6, l * 0.28, sd) * self.fine(0.4);
                let pore = if noise2(a * 1.5, b * 1.5, sd + 4) > 0.62 { -0.12 * self.fine(0.4) } else { 0.0 };
                round + groove + pore + chamfer(0.3, 0.14)
            }
            "mail" => {
                let c = self.cell.max(0.6);
                let mut best = -0.4;
                for back in 0..2 {
                    let row = (b / c).floor() + back as f64;
                    let off = if (row as i64).rem_euclid(2) == 0 { 0.0 } else { 0.5 };
                    let fx = (a / c + off).rem_euclid(1.0) - 0.5;
                    let down = (row + 1.0) - b / c; // 0 at the upper edge of the row, grows downwards
                    let reach = 0.75 + 0.55 * (1.0 - (fx * 2.0).powi(2)).max(0.0).sqrt();
                    if down <= reach {
                        let col = (a / c + off).floor() as i64;
                        let z = c * (0.24 * down - 0.30 * fx * fx - 0.16 * back as f64 - 0.12 * smooth(reach - 0.14, reach, down)) + 0.05 * hash(&[col, row as i64, sd]);
                        best = f64::max(best, z);
                    }
                }
                best + chamfer(0.2, 0.08)
            }
            _ => {
                let mut z = 0.5 * smooth(0.0, small * 0.55, e) + 0.05 * noise2(a * 0.35, b * 0.35, sd);
                let c = 2.6;
                let (ci, cj) = ((a / c).floor() as i64, (b / c).floor() as i64);
                let r = hash(&[ci, cj, sd]);
                if r > 0.62 {
                    let d = ((a / c).rem_euclid(1.0) - 0.5).hypot((b / c).rem_euclid(1.0) - 0.5) / (0.12 + 0.16 * (r - 0.62));
                    z += 0.14 * (1.0 - smooth(0.6, 1.0, d));
                }
                z
            }
        }
    }

    pub fn shade(&self, x: f64, y: f64) -> Shade {
        let d = (self.texel * 0.5).max(0.02);
        let z = self.height(x, y);
        let gx = (self.height(x + d, y) - self.height(x - d, y)) / (2.0 * d);
        let gy = (self.height(x, y + d) - self.height(x, y - d)) / (2.0 * d);
        // light from the upper left, towards the viewer
        let nl = (gx * 0.5 + gy * 0.68) / (1.0 + gx * gx + gy * gy).sqrt();
        // hollows are darker than their surroundings
        let r = 0.42;
        let around = (self.height(x + r, y) + self.height(x - r, y) + self.height(x, y + r) + self.height(x, y - r)) * 0.25;
        let hollow = (z - around).clamp(-0.4, 0.3);
        let (k, ao) = match self.preset {
            "steel" => (3.0, 4.0),
            "gold" => (3.2, 4.5),
            "bronze" => (3.0, 4.5),
            "crystal" => (4.6, 0.8),
            "pelt" => (1.5, 2.4),
            "velvet" => (3.2, 2.0),
            "jelly" => (3.0, 2.0),
            "timber" => (2.8, 5.0),
            _ => (2.8, 4.0),
        };
        let mut level = nl * k + hollow * ao + 0.45 * self.up;
        let (a, b) = (self.origin[0] + x * self.dir[0], self.origin[1] + y * self.dir[1]);
        let t = y / self.h.max(1e-6);
        let e = self.edge(x, y);
        let mut second = 0.0;
        if self.metal() {
            // broad, calm reflection bands instead of a smooth gradient
            let g = (x * 0.55 + y) * 0.42 + hash(&[self.seed, 8]) * 6.0;
            let band = (g.sin() + 0.45 * (g * 2.3 + 1.0).sin()) * 0.55;
            level += 0.55 * smooth(-0.15, 0.25, band) - 0.3 + 0.35 * (0.5 - t);
            let brush = noise2(a * 0.35, b * 6.0, self.seed + 4) * 0.12 * self.fine(0.2);
            level += brush;
            if matches!(self.work(), Work::Frame | Work::Engraved) {
                second = 1.0 - smooth(self.frame_width() - 0.06, self.frame_width() + 0.06, e);
            }
        }
        match self.preset {
            "bronze" => {
                let v = smooth(0.1, 0.5, fbm2(a * 0.5, b * 0.5, 3, self.seed + 6) + 0.25 * t - hollow * 2.0);
                second = v * 0.8;
            }
            "crystal" => {
                level += 1.1 * (0.45 - t) + 0.12 * noise2(a * 0.7, b * 0.7, self.seed);
            }
            "pelt" => level += 2.6 * z - 0.15 + 0.5 * (0.5 - t),
            "jelly" => {
                level += 0.9 * (0.45 - t);
                let s = self.w.min(self.h);
                let gl = ((x - s * 0.24) / (s * 0.13)).hypot((y - s * 0.2) / (s * 0.07));
                level += 2.0 * (1.0 - smooth(0.7, 1.1, gl));
            }
            "rock" | "ashlar" => level += 0.35 * fbm2(a * 0.22, b * 0.22, 2, self.seed + 2) + 0.3 * (0.5 - t),
            "timber" => level += 0.35 * noise2(a * 0.2, b * 0.2, self.seed + 2) + 0.25 * (0.5 - t),
            "velvet" => level += 0.4 * (0.5 - t) - 0.1,
            "hide" => level += 0.6 * (0.5 - t) + 0.3 * noise2(a * 0.3, b * 0.3, self.seed + 5),
            "bone" | "mail" => level += 0.5 * (0.5 - t),
            _ => {}
        }
        Shade { level: level.clamp(-3.0, 3.0), second: second.clamp(0.0, 1.0) }
    }
}

/// Colour for a level. Slightly stepped, so that surfaces keep the drawn look of a Minecraft texture.
pub fn color(r: &[Tone; 7], level: f64) -> Tone {
    let l = ((level + 3.0) * 2.5).round() / 2.5;
    let l = l.clamp(0.0, 6.0);
    let i = (l.floor() as usize).min(5);
    let f = l - i as f64;
    std::array::from_fn(|c| r[i][c] * (1.0 - f) + r[i + 1][c] * f)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn face(preset: &str, w: f64, h: f64) -> Face<'_> {
        Face { preset, w, h, origin: [0.0, 40.0], dir: [1.0, -1.0], upright: Some(h >= w), up: 0.0, cell: 2.0, work: Work::Auto, seed: 7, texel: 0.125 }
    }

    #[test]
    fn every_material_has_structure_and_stays_in_range() {
        for (p, _) in PRESETS {
            let f = face(p, 8.0, 8.0);
            let v: Vec<f64> = (0..64 * 64).map(|i| f.shade((i % 64) as f64 * 0.125 + 0.0625, (i / 64) as f64 * 0.125 + 0.0625).level).collect();
            let mean = v.iter().sum::<f64>() / v.len() as f64;
            let dev = (v.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / v.len() as f64).sqrt();
            assert!(v.iter().all(|x| x.is_finite()), "{p}");
            assert!(mean.abs() < 1.2, "{p}: mean {mean}");
            assert!((0.12..1.6).contains(&dev), "{p}: contrast {dev}");
        }
    }

    #[test]
    fn light_comes_from_the_upper_left() {
        let f = face("steel", 8.0, 8.0);
        let mid = f.shade(4.0, 4.0).level;
        assert!(f.shade(4.0, 0.15).level > mid + 0.4 && f.shade(4.0, 7.85).level < mid - 0.4);
        assert!(f.shade(0.15, 4.0).level > f.shade(7.85, 4.0).level + 0.8);
    }

    #[test]
    fn limbs_get_strips_and_panels_a_frame() {
        assert_eq!(face("steel", 4.0, 12.0).work(), Work::Strips);
        assert_eq!(face("gold", 8.0, 8.0).work(), Work::Frame);
        assert_eq!(face("steel", 1.0, 1.0).work(), Work::Plain);
        let coarse = Face { texel: 1.0, ..face("steel", 8.0, 8.0) };
        assert_eq!(coarse.work(), Work::Plain);
    }

    #[test]
    fn ramps_rise() {
        let lum = |c: Tone| 0.3 * c[0] + 0.6 * c[1] + 0.1 * c[2];
        for cold in [false, true] {
            let r = ramp_from([120.0, 90.0, 60.0], cold);
            assert!(r.windows(2).all(|w| lum(w[1]) > lum(w[0]) + 4.0));
        }
    }
}
