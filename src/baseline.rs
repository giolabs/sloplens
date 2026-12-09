//! Baseline: freeze the findings a repository already has so only new slop
//! counts. Findings are matched by file, rule and a fingerprint of the line
//! text, so they survive lines moving up or down.

use crate::rules::Finding;
use crate::{FileReport, rel};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;

pub const DEFAULT_PATH: &str = ".sloplens-baseline.json";

#[derive(Serialize, Deserialize)]
struct Entry {
    file: String,
    rule: String,
    fingerprint: String,
}

#[derive(Serialize, Deserialize)]
struct BaselineFile {
    version: u32,
    findings: Vec<Entry>,
}

#[derive(Default)]
pub struct Baseline {
    remaining: HashMap<(String, String, String), usize>,
}

/// FNV-1a: stable across Rust versions and platforms, unlike `DefaultHasher`.
fn fingerprint(line: &str) -> String {
    let normalized: String = line.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in normalized.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{h:016x}")
}

fn line_text(lines: &[String], line: usize) -> &str {
    lines.get(line.wrapping_sub(1)).map(String::as_str).unwrap_or("")
}

impl Baseline {
    /// `Ok(None)` when the file does not exist.
    pub fn load(path: &Path) -> Result<Option<Baseline>, String> {
        if !path.exists() {
            return Ok(None);
        }
        let raw = std::fs::read_to_string(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        let file: BaselineFile =
            serde_json::from_str(&raw).map_err(|e| format!("invalid baseline {}: {e}", path.display()))?;
        let mut remaining = HashMap::new();
        for e in file.findings {
            *remaining.entry((e.file, e.rule, e.fingerprint)).or_insert(0) += 1;
        }
        Ok(Some(Baseline { remaining }))
    }

    /// True when the finding was already in the baseline (each entry covers one finding).
    pub fn absorbs(&mut self, rel_file: &str, f: &Finding, lines: &[String]) -> bool {
        let key = (rel_file.to_string(), format!("{:?}", f.rule), fingerprint(line_text(lines, f.line)));
        match self.remaining.get_mut(&key) {
            Some(n) if *n > 0 => {
                *n -= 1;
                true
            }
            _ => false,
        }
    }

    /// Write every current finding to `path`; returns how many were frozen.
    pub fn write(path: &Path, reports: &[FileReport], root: &Path) -> Result<usize, String> {
        let mut findings = Vec::new();
        for r in reports {
            let lines: Vec<String> = std::fs::read_to_string(&r.path)
                .map_err(|e| format!("cannot read {}: {e}", r.path))?
                .split('\n')
                .map(str::to_string)
                .collect();
            let file = rel(Path::new(&r.path), root);
            findings.extend(r.findings.iter().map(|f| Entry {
                file: file.clone(),
                rule: format!("{:?}", f.rule),
                fingerprint: fingerprint(line_text(&lines, f.line)),
            }));
        }
        let count = findings.len();
        let json = serde_json::json!(BaselineFile { version: 1, findings });
        std::fs::write(path, format!("{json:#}\n")).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
        Ok(count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fingerprint_ignores_indentation() {
        assert_eq!(fingerprint("  catch (e) {}"), fingerprint("catch (e)   {}"));
        assert_ne!(fingerprint("catch (e) {}"), fingerprint("catch (err) {}"));
    }
}
