//! Minecraft NBT: reading (raw, gzip or zlib), writing (gzip) and the text form SNBT.

use std::io::{Read, Write};

use anyhow::{bail, ensure, Result};

#[derive(Clone, Debug, PartialEq)]
pub enum Tag {
    Byte(i8),
    Short(i16),
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
    Bytes(Vec<i8>),
    Str(String),
    List(Vec<Tag>),
    Map(Vec<(String, Tag)>),
    Ints(Vec<i32>),
    Longs(Vec<i64>),
}

const MAX_BYTES: u64 = 512 << 20;
const MAX_DEPTH: usize = 128;

impl Tag {
    fn id(&self) -> u8 {
        match self {
            Tag::Byte(_) => 1,
            Tag::Short(_) => 2,
            Tag::Int(_) => 3,
            Tag::Long(_) => 4,
            Tag::Float(_) => 5,
            Tag::Double(_) => 6,
            Tag::Bytes(_) => 7,
            Tag::Str(_) => 8,
            Tag::List(_) => 9,
            Tag::Map(_) => 10,
            Tag::Ints(_) => 11,
            Tag::Longs(_) => 12,
        }
    }
    pub fn get(&self, k: &str) -> Option<&Tag> {
        match self {
            Tag::Map(m) => m.iter().find(|e| e.0 == k).map(|e| &e.1),
            _ => None,
        }
    }
    pub fn str(&self) -> Option<&str> {
        match self {
            Tag::Str(s) => Some(s),
            _ => None,
        }
    }
    pub fn int(&self) -> Option<i64> {
        Some(match self {
            Tag::Byte(v) => *v as i64,
            Tag::Short(v) => *v as i64,
            Tag::Int(v) => *v as i64,
            Tag::Long(v) => *v,
            _ => return None,
        })
    }
    pub fn list(&self) -> &[Tag] {
        match self {
            Tag::List(l) => l,
            _ => &[],
        }
    }
    /// Three whole numbers, from a list or an int array.
    pub fn vec3(&self) -> Option<[i64; 3]> {
        let v: Vec<i64> = match self {
            Tag::Ints(a) => a.iter().map(|x| *x as i64).collect(),
            Tag::List(l) => l.iter().map(|t| t.int()).collect::<Option<_>>()?,
            _ => return None,
        };
        (v.len() == 3).then(|| [v[0], v[1], v[2]])
    }
    pub fn map(e: impl IntoIterator<Item = (&'static str, Tag)>) -> Tag {
        Tag::Map(e.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
    }
    pub fn s(s: impl Into<String>) -> Tag {
        Tag::Str(s.into())
    }
    /// SNBT text that `snbt` reads back to the same value.
    pub fn text(&self) -> String {
        let q = |s: &str| format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n"));
        let j = |v: Vec<String>| v.join(",");
        match self {
            Tag::Byte(v) => format!("{v}b"),
            Tag::Short(v) => format!("{v}s"),
            Tag::Int(v) => v.to_string(),
            Tag::Long(v) => format!("{v}L"),
            Tag::Float(v) => format!("{v}f"),
            Tag::Double(v) => format!("{v}d"),
            Tag::Str(s) => q(s),
            Tag::Bytes(v) => format!("[B;{}]", j(v.iter().map(|x| x.to_string()).collect())),
            Tag::Ints(v) => format!("[I;{}]", j(v.iter().map(|x| x.to_string()).collect())),
            Tag::Longs(v) => format!("[L;{}]", j(v.iter().map(|x| x.to_string()).collect())),
            Tag::List(l) => format!("[{}]", j(l.iter().map(|t| t.text()).collect())),
            Tag::Map(m) => format!("{{{}}}", j(m.iter().map(|(k, v)| format!("{}:{}", q(k), v.text())).collect())),
        }
    }
}

/// Unpacks gzip or zlib; anything else is returned as it is.
pub fn inflate(b: &[u8]) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    let n = if b.starts_with(&[0x1f, 0x8b]) {
        flate2::read::MultiGzDecoder::new(b).take(MAX_BYTES).read_to_end(&mut out)?
    } else if b.len() > 2 && b[0] == 0x78 && (b[0] as u32 * 256 + b[1] as u32) % 31 == 0 {
        flate2::read::ZlibDecoder::new(b).take(MAX_BYTES).read_to_end(&mut out)?
    } else {
        return Ok(b.to_vec());
    };
    ensure!((n as u64) < MAX_BYTES, "entpackt grösser als {} MB", MAX_BYTES >> 20);
    Ok(out)
}

pub fn gzip(b: &[u8]) -> Result<Vec<u8>> {
    let mut e = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::best());
    e.write_all(b)?;
    Ok(e.finish()?)
}

struct Rd<'a> {
    b: &'a [u8],
}

impl Rd<'_> {
    fn take(&mut self, n: usize) -> Result<&[u8]> {
        ensure!(n <= self.b.len(), "NBT endet zu früh");
        let (a, r) = self.b.split_at(n);
        self.b = r;
        Ok(a)
    }
    fn arr<const N: usize>(&mut self) -> Result<[u8; N]> {
        Ok(self.take(N)?.try_into().unwrap())
    }
    fn len(&mut self, size: usize) -> Result<usize> {
        let n = i32::from_be_bytes(self.arr()?).max(0) as usize;
        // a list cannot have more entries than bytes are left, so a broken length never eats memory
        ensure!(n.saturating_mul(size) <= self.b.len(), "NBT: Länge {n} passt nicht zur Datei");
        Ok(n)
    }
    fn str(&mut self) -> Result<String> {
        let n = u16::from_be_bytes(self.arr()?) as usize;
        Ok(from_mutf8(self.take(n)?))
    }
    fn tag(&mut self, id: u8, depth: usize) -> Result<Tag> {
        ensure!(depth < MAX_DEPTH, "NBT zu tief verschachtelt");
        Ok(match id {
            1 => Tag::Byte(self.arr::<1>()?[0] as i8),
            2 => Tag::Short(i16::from_be_bytes(self.arr()?)),
            3 => Tag::Int(i32::from_be_bytes(self.arr()?)),
            4 => Tag::Long(i64::from_be_bytes(self.arr()?)),
            5 => Tag::Float(f32::from_be_bytes(self.arr()?)),
            6 => Tag::Double(f64::from_be_bytes(self.arr()?)),
            7 => {
                let n = self.len(1)?;
                Tag::Bytes(self.take(n)?.iter().map(|b| *b as i8).collect())
            }
            8 => Tag::Str(self.str()?),
            9 => {
                let t = self.arr::<1>()?[0];
                let n = self.len((t != 0) as usize)?;
                ensure!(t != 0 || n == 0, "NBT: Liste ohne Typ");
                Tag::List((0..n).map(|_| self.tag(t, depth + 1)).collect::<Result<_>>()?)
            }
            10 => {
                let mut m = Vec::new();
                loop {
                    let t = self.arr::<1>()?[0];
                    if t == 0 {
                        break Tag::Map(m);
                    }
                    let k = self.str()?;
                    m.push((k, self.tag(t, depth + 1)?));
                }
            }
            11 => {
                let n = self.len(4)?;
                Tag::Ints((0..n).map(|_| Ok(i32::from_be_bytes(self.arr()?))).collect::<Result<_>>()?)
            }
            12 => {
                let n = self.len(8)?;
                Tag::Longs((0..n).map(|_| Ok(i64::from_be_bytes(self.arr()?))).collect::<Result<_>>()?)
            }
            _ => bail!("NBT: unbekannter Typ {id}"),
        })
    }
}

/// Java writes strings as "modified UTF-8": characters above U+FFFF as two surrogates.
fn from_mutf8(b: &[u8]) -> String {
    if let Ok(s) = std::str::from_utf8(b) {
        return s.to_string();
    }
    let mut u = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let at = |k: usize| (b.get(i + k).copied().unwrap_or(0) & 0x3f) as u16;
        let c = b[i];
        if c < 0x80 {
            u.push(c as u16);
            i += 1;
        } else if c & 0xe0 == 0xc0 {
            u.push(((c & 0x1f) as u16) << 6 | at(1));
            i += 2;
        } else {
            u.push(((c & 0x0f) as u16) << 12 | at(1) << 6 | at(2));
            i += 3;
        }
    }
    String::from_utf16_lossy(&u)
}

fn to_mutf8(s: &str) -> Vec<u8> {
    let mut o = Vec::new();
    for c in s.encode_utf16() {
        match c {
            1..=0x7f => o.push(c as u8),
            0 | 0x80..=0x7ff => o.extend([0xc0 | (c >> 6) as u8, 0x80 | (c & 0x3f) as u8]),
            _ => o.extend([0xe0 | (c >> 12) as u8, 0x80 | ((c >> 6) & 0x3f) as u8, 0x80 | (c & 0x3f) as u8]),
        }
    }
    o
}

/// Root compound of an NBT file, packed or not.
pub fn read(bytes: &[u8]) -> Result<Tag> {
    let raw = inflate(bytes)?;
    let mut r = Rd { b: &raw };
    ensure!(r.arr::<1>()?[0] == 10, "keine NBT-Datei (Compound am Anfang fehlt)");
    r.str()?;
    r.tag(10, 0)
}

/// Gzipped file with `root` as the unnamed (or named) compound.
pub fn write(root: &Tag, name: &str) -> Result<Vec<u8>> {
    let mut o = vec![10];
    put_str(&mut o, name)?;
    put(&mut o, root)?;
    gzip(&o)
}

fn put_str(o: &mut Vec<u8>, s: &str) -> Result<()> {
    let b = to_mutf8(s);
    ensure!(b.len() <= u16::MAX as usize, "NBT-Text länger als 65535 Byte");
    o.extend((b.len() as u16).to_be_bytes());
    o.extend(b);
    Ok(())
}

fn put(o: &mut Vec<u8>, t: &Tag) -> Result<()> {
    match t {
        Tag::Byte(v) => o.push(*v as u8),
        Tag::Short(v) => o.extend(v.to_be_bytes()),
        Tag::Int(v) => o.extend(v.to_be_bytes()),
        Tag::Long(v) => o.extend(v.to_be_bytes()),
        Tag::Float(v) => o.extend(v.to_be_bytes()),
        Tag::Double(v) => o.extend(v.to_be_bytes()),
        Tag::Bytes(v) => {
            o.extend((v.len() as i32).to_be_bytes());
            o.extend(v.iter().map(|b| *b as u8));
        }
        Tag::Str(s) => put_str(o, s)?,
        Tag::List(l) => {
            let id = l.first().map_or(0, |t| t.id());
            ensure!(l.iter().all(|t| t.id() == id), "NBT-Liste mit gemischten Typen");
            o.push(id);
            o.extend((l.len() as i32).to_be_bytes());
            for t in l {
                put(o, t)?;
            }
        }
        Tag::Map(m) => {
            for (k, v) in m {
                o.push(v.id());
                put_str(o, k)?;
                put(o, v)?;
            }
            o.push(0);
        }
        Tag::Ints(v) => {
            o.extend((v.len() as i32).to_be_bytes());
            v.iter().for_each(|x| o.extend(x.to_be_bytes()));
        }
        Tag::Longs(v) => {
            o.extend((v.len() as i32).to_be_bytes());
            v.iter().for_each(|x| o.extend(x.to_be_bytes()));
        }
    }
    Ok(())
}

/// Text form as in Minecraft commands: `{LootTable:"minecraft:chests/igloo_chest",Slot:3b}`.
pub fn snbt(s: &str) -> Result<Tag> {
    let mut p = Sn { s: s.chars().collect(), i: 0 };
    let t = p.value(0)?;
    p.ws();
    ensure!(p.i == p.s.len(), "SNBT: unerwartet «{}»", p.s[p.i..].iter().collect::<String>());
    Ok(t)
}

struct Sn {
    s: Vec<char>,
    i: usize,
}

impl Sn {
    fn ws(&mut self) {
        while self.s.get(self.i).is_some_and(|c| c.is_whitespace()) {
            self.i += 1;
        }
    }
    fn eat(&mut self, c: char) -> bool {
        self.ws();
        let ok = self.s.get(self.i) == Some(&c);
        self.i += ok as usize;
        ok
    }
    fn quoted(&mut self) -> Result<Option<String>> {
        self.ws();
        let Some(q @ ('"' | '\'')) = self.s.get(self.i).copied() else { return Ok(None) };
        let mut o = String::new();
        self.i += 1;
        loop {
            match self.s.get(self.i) {
                None => bail!("SNBT: Anführungszeichen nicht geschlossen"),
                Some('\\') => {
                    let c = self.s.get(self.i + 1).copied().unwrap_or('\\');
                    o.push(if c == 'n' { '\n' } else { c });
                    self.i += 2;
                }
                Some(c) if *c == q => {
                    self.i += 1;
                    return Ok(Some(o));
                }
                Some(c) => {
                    o.push(*c);
                    self.i += 1;
                }
            }
        }
    }
    fn word(&mut self) -> String {
        self.ws();
        let a = self.i;
        while self.s.get(self.i).is_some_and(|c| c.is_alphanumeric() || "_-.+".contains(*c)) {
            self.i += 1;
        }
        self.s[a..self.i].iter().collect()
    }
    fn value(&mut self, depth: usize) -> Result<Tag> {
        ensure!(depth < MAX_DEPTH, "SNBT zu tief verschachtelt");
        if self.eat('{') {
            let mut m = Vec::new();
            while !self.eat('}') {
                let k = match self.quoted()? {
                    Some(k) => k,
                    None => self.word(),
                };
                ensure!(!k.is_empty() && self.eat(':'), "SNBT: erwartet name:wert");
                m.push((k, self.value(depth + 1)?));
                if !self.eat(',') {
                    ensure!(self.eat('}'), "SNBT: «,» oder «}}» fehlt");
                    break;
                }
            }
            return Ok(Tag::Map(m));
        }
        if self.eat('[') {
            let kind = match (self.s.get(self.i), self.s.get(self.i + 1)) {
                (Some(k @ ('B' | 'I' | 'L')), Some(';')) => {
                    self.i += 2;
                    Some(self.s[self.i - 2]).filter(|c| c == k)
                }
                _ => None,
            };
            let mut l = Vec::new();
            while !self.eat(']') {
                l.push(self.value(depth + 1)?);
                if !self.eat(',') {
                    ensure!(self.eat(']'), "SNBT: «,» oder «]» fehlt");
                    break;
                }
            }
            let n = || l.iter().map(|t| t.int().unwrap_or(0));
            return Ok(match kind {
                Some('B') => Tag::Bytes(n().map(|v| v as i8).collect()),
                Some('I') => Tag::Ints(n().map(|v| v as i32).collect()),
                Some(_) => Tag::Longs(n().collect()),
                None => Tag::List(l),
            });
        }
        if let Some(s) = self.quoted()? {
            return Ok(Tag::Str(s));
        }
        let w = self.word();
        ensure!(!w.is_empty(), "SNBT: Wert fehlt");
        let (n, suffix) = w.split_at(w.len() - w.chars().last().map_or(0, |c| c.len_utf8()));
        let num = match suffix {
            "b" | "B" => n.parse().ok().map(Tag::Byte),
            "s" | "S" => n.parse().ok().map(Tag::Short),
            "l" | "L" => n.parse().ok().map(Tag::Long),
            "f" | "F" => n.parse().ok().map(Tag::Float),
            "d" | "D" => n.parse().ok().map(Tag::Double),
            _ => w.parse().ok().map(Tag::Int).or_else(|| w.parse().ok().map(Tag::Double)),
        };
        Ok(match (num, w.as_str()) {
            (_, "true") => Tag::Byte(1),
            (_, "false") => Tag::Byte(0),
            (Some(t), _) => t,
            _ => Tag::Str(w),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_with_every_type() {
        let t = snbt(r#"{a:1b,b:-3s,c:77,d:9L,e:1.5f,f:2.25,g:"ä «x» 🐉",h:[1,2],i:[I;4,5],j:[B;1b],k:[L;3l],m:{n:[]},o:true,p:stein}"#).unwrap();
        assert_eq!(read(&write(&t, "").unwrap()).unwrap(), t);
        assert_eq!(snbt(&t.text()).unwrap(), t);
        assert_eq!(t.get("o"), Some(&Tag::Byte(1)));
        assert_eq!(t.get("i").and_then(|i| i.vec3()), None);
        assert_eq!(t.get("p").and_then(|p| p.str()), Some("stein"));
    }

    #[test]
    fn broken_files_are_errors_not_panics() {
        let good = inflate(&write(&snbt("{a:[I;1,2,3],b:[{c:1}],s:\"hallo\"}").unwrap(), "").unwrap()).unwrap();
        for n in 0..good.len() {
            assert!(read(&good[..n]).is_err(), "{n}");
        }
        for i in 0..good.len() {
            let mut b = good.clone();
            b[i] ^= 0xff;
            let _ = read(&b);
        }
        assert!(snbt("{a:").is_err() && snbt("[1,2").is_err() && snbt("{a:1}}").is_err());
    }
}
