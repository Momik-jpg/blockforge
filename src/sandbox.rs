//! Optional file sandbox. When a root is set (the MCP server sets `BLOCKFORGE_ROOT` for the
//! commands it runs through `werkstatt`), every file blockforge reads or writes must lie inside
//! it, also via symlinks, linked textures, Java parent models or `..` in a path.
//! Without a root nothing is restricted (normal command-line use).

use std::path::{Component, Path, PathBuf};
use std::sync::OnceLock;

static ROOT: OnceLock<Option<PathBuf>> = OnceLock::new();

/// Environment variable that switches the sandbox on.
pub const ENV: &str = "BLOCKFORGE_ROOT";

fn root() -> Option<&'static PathBuf> {
    ROOT.get_or_init(|| {
        std::env::var_os(ENV).filter(|v| !v.is_empty()).map(|v| {
            let p = PathBuf::from(v);
            std::fs::canonicalize(&p).unwrap_or(p)
        })
    })
    .as_ref()
}

/// Lexically resolves `.` and `..` (works for paths that don't exist yet).
pub fn normalize(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            other => out.push(other.as_os_str()),
        }
    }
    out
}

/// The real location of a path with all symlinks resolved; for a file that does not exist yet,
/// its nearest existing folder is resolved and the rest appended.
pub fn real_path(p: &Path) -> PathBuf {
    let mut existing = p.to_path_buf();
    let mut rest = Vec::new();
    while !existing.exists() {
        match (existing.file_name().map(|n| n.to_os_string()), existing.parent()) {
            (Some(n), Some(parent)) => {
                rest.push(n);
                existing = parent.to_path_buf();
            }
            _ => return p.to_path_buf(),
        }
    }
    let mut out = std::fs::canonicalize(&existing).unwrap_or(existing);
    for n in rest.iter().rev() {
        out.push(n);
    }
    out
}

/// Is `f` equal to or below `r`? Case-insensitive and slash-agnostic (Windows).
pub fn within(f: &Path, r: &Path) -> bool {
    // Windows: canonicalize returns verbatim paths (\\?\C:\…), absolute() plain ones (C:\…)
    let lower = |x: &Path| {
        let s = x.to_string_lossy().to_lowercase().replace('/', "\\");
        s.strip_prefix("\\\\?\\unc\\").map(|r| format!("\\\\{r}")).or_else(|| s.strip_prefix("\\\\?\\").map(String::from)).unwrap_or(s)
    };
    let (f, r) = (lower(f), lower(r));
    f == r || f.starts_with(&format!("{}\\", r.trim_end_matches('\\')))
}

/// Like `real_path`, but refuses (None) a path whose missing tail contains `..`, where the
/// operating system's own resolution could differ from a lexical one.
fn real_path_strict(p: &Path) -> Option<PathBuf> {
    let mut existing = p.to_path_buf();
    let mut rest = Vec::new();
    while !existing.exists() {
        let name = existing.file_name()?.to_os_string();
        rest.push(name);
        existing = existing.parent()?.to_path_buf();
    }
    let mut out = std::fs::canonicalize(&existing).ok()?;
    for n in rest.iter().rev() {
        out.push(n);
    }
    Some(out)
}

/// Refuses a path outside the sandbox root (if one is set). Both checks work on the real
/// location (symlinks, `..`, Windows short names like RUNNER~1 resolved): once after a lexical
/// `..` clean-up and once exactly as the operating system would open the path.
pub fn check(p: &Path) -> anyhow::Result<()> {
    let Some(r) = root() else { return Ok(()) };
    // the parent of a bare file name is "", which means the current folder
    let p = if p.as_os_str().is_empty() { Path::new(".") } else { p };
    let abs = std::path::absolute(p).unwrap_or_else(|_| p.to_path_buf());
    let lexical = within(&real_path(&normalize(&abs)), r);
    let os = real_path_strict(&abs).is_some_and(|x| within(&x, r));
    if lexical && os {
        Ok(())
    } else {
        anyhow::bail!("Pfad {} liegt ausserhalb des erlaubten Ordners {}", p.display(), r.display())
    }
}

pub fn read(p: &Path) -> anyhow::Result<Vec<u8>> {
    check(p)?;
    std::fs::read(p).map_err(|e| anyhow::anyhow!("{} kann nicht gelesen werden: {e}", p.display()))
}

pub fn read_string(p: &Path) -> anyhow::Result<String> {
    check(p)?;
    std::fs::read_to_string(p).map_err(|e| anyhow::anyhow!("{} kann nicht gelesen werden: {e}", p.display()))
}

/// Writes a file, creating missing folders.
pub fn write(p: &Path, bytes: impl AsRef<[u8]>) -> anyhow::Result<()> {
    check(p)?;
    if let Some(d) = p.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(d)?;
    }
    std::fs::write(p, bytes).map_err(|e| anyhow::anyhow!("{} kann nicht geschrieben werden: {e}", p.display()))
}

pub fn create_dir_all(p: &Path) -> anyhow::Result<()> {
    check(p)?;
    if p.as_os_str().is_empty() {
        return Ok(());
    }
    std::fs::create_dir_all(p)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn within_handles_windows_forms() {
        assert!(within(Path::new(r"C:\Proj\a.bf"), Path::new(r"\\?\C:\proj")));
        assert!(within(Path::new("C:/proj/sub/x.png"), Path::new(r"c:\Proj\")));
        assert!(!within(Path::new(r"C:\projekt2\x.bf"), Path::new(r"C:\proj")));
        assert!(within(Path::new(r"\\srv\share\m.bf"), Path::new(r"\\?\UNC\srv\share")));
        assert_eq!(normalize(Path::new("/a/b/../c/./d")), PathBuf::from("/a/c/d"));
    }
}
