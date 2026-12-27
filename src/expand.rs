//! Variables, loops and parts for `.bf` and `.bau`. Runs before the line parsers, so every
//! statement of both languages can use them and error messages keep the original line number.
//!
//! ```text
//! let r = 6                      a value
//! {r*2+1}                        an expression, replaced by its number
//! repeat i 0 5 … end             i = 0,1,…,5 (optional: step 2)
//! if i%2==0 … else … end
//! part säule x z … end           a reusable block with parameters
//! use säule 3 {r}
//! include umr/teile            parts from an add-on
//! ```

use std::collections::HashMap;

use crate::parse::{err, strip_comment, BfError};

/// One line after expansion, with the line it came from.
#[derive(Clone, Debug, PartialEq)]
pub struct Src {
    pub no: usize,
    pub text: String,
}

/// Languages share one mechanism; `include` lines carry the line number of the include.
const MAX_LINES: usize = 200_000;
const MAX_DEPTH: usize = 32;

type Vars = HashMap<String, f64>;

struct Part {
    args: Vec<String>,
    body: Vec<Src>,
}

/// Expands a whole source text. Texts without `let`, `repeat`, `if`, `part`, `use` or `{…}` pass
/// through unchanged.
pub fn expand(src: &str) -> Result<Vec<Src>, BfError> {
    let lines: Vec<Src> = src
        .lines()
        .enumerate()
        .map(|(i, l)| Src { no: i + 1, text: strip_comment(l).trim_end().to_string() })
        .filter(|l| !l.text.trim().is_empty())
        .collect();
    let mut out = Vec::new();
    run(&lines, &mut Vars::new(), &mut HashMap::new(), &mut out, 0)?;
    Ok(out)
}

fn first(l: &Src) -> &str {
    l.text.split_whitespace().next().unwrap_or("")
}

/// Index of the matching `end` (and of an `else` on the same level).
fn block_end(lines: &[Src], start: usize) -> Result<(usize, Option<usize>), BfError> {
    let mut depth = 0;
    let mut other = None;
    for (i, l) in lines.iter().enumerate().skip(start) {
        match first(l) {
            "repeat" | "if" | "part" => depth += 1,
            "else" if depth == 1 => other = Some(i),
            "end" => {
                depth -= 1;
                if depth == 0 {
                    return Ok((i, other));
                }
            }
            _ => {}
        }
    }
    err(lines[start].no, format!("«{}» ohne passendes end", first(&lines[start])))
}

fn run(lines: &[Src], vars: &mut Vars, parts: &mut HashMap<String, std::rc::Rc<Part>>, out: &mut Vec<Src>, depth: usize) -> Result<(), BfError> {
    if let (true, Some(l)) = (depth > MAX_DEPTH, lines.first()) {
        return err(l.no, format!("zu tief verschachtelt (höchstens {MAX_DEPTH}); ruft sich ein part selbst auf?"));
    }
    let mut i = 0;
    while i < lines.len() {
        let l = &lines[i];
        match first(l) {
            "let" => {
                let rest = l.text.trim_start()[3..].trim();
                let Some((n, e)) = rest.split_once('=') else { return err(l.no, "erwartet: let name = ausdruck") };
                let n = ident(n.trim(), l.no)?;
                let v = eval(e, vars, l.no)?;
                vars.insert(n, v);
            }
            "repeat" => {
                let (end, _) = block_end(lines, i)?;
                let head = fill(&l.text, vars, l.no)?;
                let t: Vec<&str> = head.split_whitespace().collect();
                if t.len() != 4 && !(t.len() == 6 && t[4] == "step") {
                    return err(l.no, "erwartet: repeat i von bis [step s], z. B. repeat i 0 5");
                }
                let name = ident(t[1], l.no)?;
                let (a, b) = (eval(t[2], vars, l.no)?, eval(t[3], vars, l.no)?);
                let step = if t.len() == 6 { eval(t[5], vars, l.no)? } else { 1.0 };
                if step == 0.0 {
                    return err(l.no, "step darf nicht 0 sein");
                }
                let n = ((b - a) / step + 1e-9).floor();
                if n > MAX_LINES as f64 {
                    return err(l.no, format!("repeat mit {n} Durchläufen ist zu gross"));
                }
                let old = vars.get(&name).copied();
                for k in 0..=(n as i64) {
                    vars.insert(name.clone(), a + step * k as f64);
                    run(&lines[i + 1..end], vars, parts, out, depth + 1)?;
                }
                match old {
                    Some(v) => vars.insert(name, v),
                    None => vars.remove(&name),
                };
                i = end;
            }
            "if" => {
                let (end, other) = block_end(lines, i)?;
                let yes = eval(&l.text.trim_start()[2..], vars, l.no)? != 0.0;
                let mid = other.unwrap_or(end);
                let body = if yes { &lines[i + 1..mid] } else { &lines[(mid + 1).min(end)..end] };
                run(body, vars, parts, out, depth + 1)?;
                i = end;
            }
            "include" => {
                let n = l.text.trim_start()[7..].trim();
                let (_, text) = crate::addon::file("parts", n).map_err(|e| BfError { line: l.no, msg: format!("{e:#}") })?;
                let inner: Vec<Src> = text.lines().map(|t| Src { no: l.no, text: strip_comment(t).trim_end().to_string() }).filter(|t| !t.text.trim().is_empty()).collect();
                run(&inner, vars, parts, out, depth + 1)?;
            }
            "part" => {
                let (end, _) = block_end(lines, i)?;
                let mut t = l.text.split_whitespace().skip(1);
                let Some(n) = t.next() else { return err(l.no, "part braucht einen Namen") };
                let args = t.map(|a| ident(a, l.no)).collect::<Result<_, _>>()?;
                parts.insert(n.to_string(), std::rc::Rc::new(Part { args, body: lines[i + 1..end].to_vec() }));
                i = end;
            }
            "use" => {
                let text = fill(&l.text, vars, l.no)?;
                let t: Vec<&str> = text.split_whitespace().collect();
                let n = t.get(1).copied().unwrap_or("");
                let Some(p) = parts.get(n).cloned() else {
                    return err(l.no, format!("part «{n}» gibt es (weiter oben) nicht.{}", crate::did_you_mean(n, parts.keys().map(|k| k.as_str()))));
                };
                if t.len() - 2 != p.args.len() {
                    return err(l.no, format!("part «{n}» braucht {} Werte ({}), bekommen: {}", p.args.len(), p.args.join(" "), t.len() - 2));
                }
                let mut inner = vars.clone();
                for (a, v) in p.args.iter().zip(&t[2..]) {
                    inner.insert(a.clone(), eval(v, vars, l.no)?);
                }
                run(&p.body, &mut inner, parts, out, depth + 1)?;
            }
            "end" | "else" => return err(l.no, format!("«{}» ohne repeat, if oder part davor", first(l))),
            _ => {
                if out.len() >= MAX_LINES {
                    return err(l.no, format!("mehr als {MAX_LINES} Zeilen nach dem Ausklappen"));
                }
                out.push(Src { no: l.no, text: fill(&l.text, vars, l.no)? });
            }
        }
        i += 1;
    }
    Ok(())
}

fn ident(s: &str, no: usize) -> Result<String, BfError> {
    let ok = s.chars().next().is_some_and(|c| c.is_alphabetic() || c == '_') && s.chars().all(|c| c.is_alphanumeric() || c == '_');
    if ok { Ok(s.to_string()) } else { err(no, format!("Name «{s}» ist ungültig (Buchstaben, Ziffern, _)")) }
}

/// Replaces every `{ausdruck}` by its value.
fn fill(text: &str, vars: &Vars, no: usize) -> Result<String, BfError> {
    if !text.contains('{') {
        return Ok(text.to_string());
    }
    let mut out = String::new();
    let mut rest = text;
    while let Some(a) = rest.find('{') {
        out.push_str(&rest[..a]);
        // SNBT and JSON use braces too: only {…} without a colon or quote is an expression
        let Some(b) = rest[a..].find('}').map(|b| a + b) else { return err(no, "«{» ohne «}»") };
        let e = &rest[a + 1..b];
        if e.contains([':', '"', '{']) || e.trim().is_empty() {
            out.push_str(&rest[a..]);
            return Ok(out);
        }
        out.push_str(&number(eval(e, vars, no)?));
        rest = &rest[b + 1..];
    }
    out.push_str(rest);
    Ok(out)
}

/// Shortest text of a value: whole numbers without a point, otherwise up to 4 digits.
fn number(v: f64) -> String {
    let r = (v * 1e4).round() / 1e4;
    if r == 0.0 { "0".into() } else { format!("{r}") }
}

pub fn eval(e: &str, vars: &Vars, no: usize) -> Result<f64, BfError> {
    let mut p = Ex { s: e.chars().collect(), i: 0, vars, no, depth: 0 };
    let v = p.or()?;
    p.skip();
    if p.i < p.s.len() {
        return err(no, format!("Ausdruck «{}»: unerwartet «{}»", e.trim(), p.s[p.i..].iter().collect::<String>()));
    }
    if !v.is_finite() {
        return err(no, format!("Ausdruck «{}» ergibt keine Zahl (durch 0 geteilt?)", e.trim()));
    }
    Ok(v)
}

struct Ex<'a> {
    s: Vec<char>,
    i: usize,
    vars: &'a Vars,
    no: usize,
    depth: usize,
}

impl Ex<'_> {
    fn skip(&mut self) {
        while self.i < self.s.len() && self.s[self.i].is_whitespace() {
            self.i += 1;
        }
    }
    fn eat(&mut self, t: &str) -> bool {
        self.skip();
        let ok = t.chars().enumerate().all(|(k, c)| self.s.get(self.i + k) == Some(&c));
        if ok {
            self.i += t.chars().count();
        }
        ok
    }
    fn or(&mut self) -> Result<f64, BfError> {
        let mut a = self.and()?;
        while self.eat("||") {
            let b = self.and()?;
            a = (a != 0.0 || b != 0.0) as u8 as f64;
        }
        Ok(a)
    }
    fn and(&mut self) -> Result<f64, BfError> {
        let mut a = self.cmp()?;
        while self.eat("&&") {
            let b = self.cmp()?;
            a = (a != 0.0 && b != 0.0) as u8 as f64;
        }
        Ok(a)
    }
    fn cmp(&mut self) -> Result<f64, BfError> {
        let a = self.sum()?;
        type Op = fn(f64, f64) -> bool;
        let ops: [(&str, Op); 6] = [
            ("==", |a, b| (a - b).abs() < 1e-9),
            ("!=", |a, b| (a - b).abs() >= 1e-9),
            ("<=", |a, b| a <= b + 1e-9),
            (">=", |a, b| a + 1e-9 >= b),
            ("<", |a, b| a < b),
            (">", |a, b| a > b),
        ];
        for (t, f) in ops {
            if self.eat(t) {
                let b = self.sum()?;
                return Ok(f(a, b) as u8 as f64);
            }
        }
        Ok(a)
    }
    fn sum(&mut self) -> Result<f64, BfError> {
        let mut a = self.product()?;
        loop {
            if self.eat("+") {
                a += self.product()?;
            } else if self.eat("-") {
                a -= self.product()?;
            } else {
                return Ok(a);
            }
        }
    }
    fn product(&mut self) -> Result<f64, BfError> {
        let mut a = self.unary()?;
        loop {
            if self.eat("*") {
                a *= self.unary()?;
            } else if self.eat("/") {
                a /= self.unary()?;
            } else if self.eat("%") {
                a = a.rem_euclid(self.unary()?);
            } else {
                return Ok(a);
            }
        }
    }
    fn unary(&mut self) -> Result<f64, BfError> {
        self.depth += 1;
        if self.depth > 200 {
            return err(self.no, "Ausdruck zu tief verschachtelt");
        }
        let v = if self.eat("-") {
            -self.unary()?
        } else if self.eat("(") {
            let v = self.or()?;
            if !self.eat(")") {
                return err(self.no, "«(» ohne «)» im Ausdruck");
            }
            v
        } else {
            self.atom()?
        };
        self.depth -= 1;
        Ok(v)
    }
    fn atom(&mut self) -> Result<f64, BfError> {
        self.skip();
        let a = self.i;
        while self.i < self.s.len() && (self.s[self.i].is_alphanumeric() || matches!(self.s[self.i], '_' | '.')) {
            self.i += 1;
        }
        let w: String = self.s[a..self.i].iter().collect();
        if w.is_empty() {
            return err(self.no, format!("Ausdruck «{}»: Zahl oder Name fehlt", self.s.iter().collect::<String>().trim()));
        }
        if w.starts_with(|c: char| c.is_ascii_digit() || c == '.') {
            return w.parse().or_else(|_| err(self.no, format!("«{w}» ist keine Zahl")));
        }
        if self.eat("(") {
            let mut v = Vec::new();
            if !self.eat(")") {
                loop {
                    v.push(self.or()?);
                    if self.eat(")") {
                        break;
                    }
                    if !self.eat(",") {
                        return err(self.no, format!("{w}(…): «,» oder «)» fehlt"));
                    }
                }
            }
            return self.call(&w, &v);
        }
        match self.vars.get(&w) {
            Some(v) => Ok(*v),
            None if w == "pi" => Ok(std::f64::consts::PI),
            None => err(self.no, format!("Name «{w}» ist nicht gesetzt (let {w} = …).{}", crate::did_you_mean(&w, self.vars.keys().map(|k| k.as_str())))),
        }
    }
    fn call(&self, f: &str, v: &[f64]) -> Result<f64, BfError> {
        Ok(match (f, v) {
            ("sin", [a]) => a.to_radians().sin(),
            ("cos", [a]) => a.to_radians().cos(),
            ("atan2", [y, x]) => y.atan2(*x).to_degrees(),
            ("sqrt", [a]) => a.sqrt(),
            ("abs", [a]) => a.abs(),
            ("floor", [a]) => a.floor(),
            ("ceil", [a]) => a.ceil(),
            ("round", [a]) => a.round(),
            ("pow", [a, b]) => a.powf(*b),
            ("min", [_, ..]) => v.iter().cloned().fold(f64::MAX, f64::min),
            ("max", [_, ..]) => v.iter().cloned().fold(f64::MIN, f64::max),
            // the same arguments always give the same value, so builds stay reproducible
            ("rand", [_, ..]) => crate::noise::hash(&v.iter().map(|x| (x * 1000.0).round() as i64).collect::<Vec<_>>()),
            _ => return err(self.no, format!("Funktion {f} mit {} Werten gibt es nicht (sin cos atan2 sqrt abs floor ceil round pow min max rand)", v.len())),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(s: &str) -> Vec<String> {
        expand(s).unwrap().into_iter().map(|l| l.text.trim().to_string()).collect()
    }

    #[test]
    fn loops_parts_and_values() {
        assert_eq!(t("let r = 3\nrepeat i 0 2\n cube c{i} {r*i+0.5}\nend"), ["cube c0 0.5", "cube c1 3.5", "cube c2 6.5"]);
        assert_eq!(t("part a x\nif x>1\nbig {x}\nelse\nsmall {x}\nend\nend\nuse a 1\nuse a {1+1}"), ["small 1", "big 2"]);
        assert_eq!(t("repeat i 4 0 step -2\nx {i}\nend"), ["x 4", "x 2", "x 0"]);
        assert_eq!(t("a {round(cos(60)*10)} {7%4} {-(2+1)}"), ["a 5 3 -3"]);
    }

    #[test]
    fn nbt_braces_stay() {
        assert_eq!(t(r#"nbt 1 2 3 {Items:[{id:"a"}]}"#), [r#"nbt 1 2 3 {Items:[{id:"a"}]}"#]);
    }

    #[test]
    fn errors_name_the_line() {
        assert_eq!(expand("a\nrepeat i 0 3\nb").unwrap_err().line, 2);
        assert_eq!(expand("a\n\nb {foo}").unwrap_err().line, 3);
        assert!(expand("part a\nuse a\nend\nuse a").unwrap_err().msg.contains("verschachtelt"));
        assert!(expand("x {1/0}").is_err());
    }
}
