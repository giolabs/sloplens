//! `--save`: write the report to `.sloplens/reports/<branch>.md` (or the
//! configured directory), optionally keeping a dated copy per run.

use crate::config::Config;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

pub const DEFAULT_DIR: &str = ".sloplens/reports";

/// Current branch (also before the first commit), or "local" outside git or on a detached HEAD.
fn branch(root: &Path) -> String {
    Command::new("git")
        .args(["-c", "core.fsmonitor=", "symbolic-ref", "--quiet", "--short", "HEAD"])
        .current_dir(root)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|b| !b.is_empty())
        .unwrap_or_else(|| "local".into())
}

/// `feature/login` -> `feature-login`, `fix/#42 pago` -> `fix-42-pago`.
pub fn file_name(branch: &str) -> String {
    let mut out = String::new();
    for c in branch.chars() {
        if c.is_ascii_alphanumeric() || c == '.' || c == '_' {
            out.push(c);
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    let trimmed = out.trim_matches(|c| c == '-' || c == '.');
    if trimmed.is_empty() { "local".into() } else { trimmed.to_string() }
}

/// UTC timestamp as `YYYY-MM-DD-HHMM`, without a date library.
fn timestamp() -> String {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let (days, rem) = (secs / 86_400, secs % 86_400);
    // civil-from-days (Howard Hinnant's algorithm)
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}-{:02}{:02}", rem / 3600, (rem % 3600) / 60)
}

fn write(path: &Path, content: &str) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    }
    std::fs::write(path, content).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

/// Save the report; returns the path of the latest copy.
pub fn save(root: &Path, cfg: &Config, report: &str) -> Result<PathBuf, String> {
    let dir = root.join(cfg.reports.dir.as_deref().unwrap_or(DEFAULT_DIR));
    if cfg.reports.dir.is_none() {
        // keep the default location out of git without touching the project's .gitignore
        write(&root.join(".sloplens/.gitignore"), "# Created by sloplens: reports stay local.\n*\n")?;
    }
    let name = file_name(&branch(root));
    let latest = dir.join(format!("{name}.md"));
    write(&latest, report)?;
    if cfg.reports.history {
        write(&dir.join(&name).join(format!("{}.md", timestamp())), report)?;
    }
    Ok(latest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn branch_names_become_file_names() {
        assert_eq!(file_name("feature/login"), "feature-login");
        assert_eq!(file_name("fix/#42 pago"), "fix-42-pago");
        assert_eq!(file_name("main"), "main");
        assert_eq!(file_name("///"), "local");
    }

    #[test]
    fn timestamp_shape() {
        let t = timestamp();
        assert_eq!(t.len(), 15);
        assert_eq!(&t[4..5], "-");
    }
}
