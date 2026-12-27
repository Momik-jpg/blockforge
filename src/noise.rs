//! Reproducible noise for terrain and material patches: same seed, same result, on every system.

/// Hash of whole numbers, evenly spread in 0..1.
pub fn hash(v: &[i64]) -> f64 {
    let mut h: u64 = 0x9e37_79b9_7f4a_7c15;
    for x in v {
        h ^= (*x as u64).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        h = (h ^ (h >> 30)).wrapping_mul(0x94d0_49bb_1331_11eb);
        h ^= h >> 31;
    }
    (h >> 11) as f64 / (1u64 << 53) as f64
}

fn smooth(t: f64) -> f64 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// Gradient noise in about -1..1.
pub fn noise2(x: f64, z: f64, seed: i64) -> f64 {
    let (ix, iz) = (x.floor(), z.floor());
    let (fx, fz) = (x - ix, z - iz);
    let g = |dx: i64, dz: i64| {
        let a = hash(&[ix as i64 + dx, iz as i64 + dz, seed]) * std::f64::consts::TAU;
        a.cos() * (fx - dx as f64) + a.sin() * (fz - dz as f64)
    };
    let (u, v) = (smooth(fx), smooth(fz));
    lerp(lerp(g(0, 0), g(1, 0), u), lerp(g(0, 1), g(1, 1), u), v) * 1.414
}

/// Value noise in -1..1.
pub fn noise3(p: [f64; 3], seed: i64) -> f64 {
    let i = p.map(|v| v.floor());
    let f = [smooth(p[0] - i[0]), smooth(p[1] - i[1]), smooth(p[2] - i[2])];
    let c = |x: i64, y: i64, z: i64| hash(&[i[0] as i64 + x, i[1] as i64 + y, i[2] as i64 + z, seed, 3]) * 2.0 - 1.0;
    let layer = |z| lerp(lerp(c(0, 0, z), c(1, 0, z), f[0]), lerp(c(0, 1, z), c(1, 1, z), f[0]), f[1]);
    lerp(layer(0), layer(1), f[2])
}

/// Several octaves on top of each other, about -1..1.
pub fn fbm2(x: f64, z: f64, octaves: u32, seed: i64) -> f64 {
    let (mut a, mut f, mut s, mut n) = (1.0, 1.0, 0.0, 0.0);
    for o in 0..octaves {
        s += a * noise2(x * f, z * f, seed + o as i64 * 101);
        n += a;
        a *= 0.5;
        f *= 2.03;
    }
    s / n
}

/// Sharp mountain ridges, 0..1.
pub fn ridge2(x: f64, z: f64, octaves: u32, seed: i64) -> f64 {
    let (mut a, mut f, mut s, mut n, mut w) = (1.0, 1.0, 0.0, 0.0, 1.0);
    for o in 0..octaves {
        let r = (1.0 - noise2(x * f, z * f, seed + o as i64 * 131).abs()).clamp(0.0, 1.0);
        let r = r * r * w;
        w = (r * 1.6).clamp(0.0, 1.0);
        s += a * r;
        n += a;
        a *= 0.5;
        f *= 2.07;
    }
    s / n
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noise_is_bounded_and_repeatable() {
        for i in 0..2000 {
            let (x, z) = (i as f64 * 0.37, i as f64 * -0.21);
            assert!(fbm2(x, z, 5, 7).abs() <= 1.2);
            assert!((0.0..=1.0).contains(&ridge2(x, z, 5, 7)));
            assert_eq!(noise2(x, z, 3), noise2(x, z, 3));
        }
        let mean: f64 = (0..5000).map(|i| hash(&[i])).sum::<f64>() / 5000.0;
        assert!((mean - 0.5).abs() < 0.02);
    }
}
