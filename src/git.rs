//! Git integration: added lines per file for --diff, --staged and the Stop hook.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::Command;

fn git(args: &[&str], cwd: &Path) -> Option<String> {
    let out = Command::new("git")
        .args(["-c", "core.fsmonitor=", "-c", "core.hooksPath=/dev/null"])
        .args(args)
        .current_dir(cwd)
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

pub fn toplevel(cwd: &Path) -> Option<PathBuf> {
    git(&["rev-parse", "--show-toplevel"], cwd).map(|s| PathBuf::from(s.trim()))
}

pub fn is_repo(cwd: &Path) -> bool {
    git(&["rev-parse", "--git-dir"], cwd).is_some()
}

/// Map canonical file path -> added line numbers. Untracked files count as fully added.
pub fn added_lines(
    cwd: &Path,
    base: Option<&str>,
    staged: bool,
    untracked: bool,
) -> Result<HashMap<PathBuf, HashSet<usize>>, String> {
    let mut args = vec!["diff", "-U0", "--no-color", "--no-ext-diff"];
    if staged {
        args.push("--cached");
    } else if let Some(b) = base {
        args.push(b);
    }
    let out = git(&args, cwd).ok_or_else(|| format!("git diff failed in {}", cwd.display()))?;
    let top = toplevel(cwd).unwrap_or_else(|| cwd.to_path_buf());
    let mut result: HashMap<PathBuf, HashSet<usize>> = HashMap::new();
    let mut cur: Option<PathBuf> = None;
    for line in out.lines() {
        if let Some(name) = line.strip_prefix("+++ ") {
            cur = name
                .strip_prefix("b/")
                .map(|n| top.join(n))
                .and_then(|p| p.canonicalize().ok());
            if let Some(c) = &cur {
                result.entry(c.clone()).or_default();
            }
        } else if line.starts_with("@@") {
            let (Some(c), Some(plus)) =
                (&cur, line.split_whitespace().find(|t| t.starts_with('+')))
            else {
                continue;
            };
            let mut it = plus[1..].split(',');
            let start: usize = it.next().and_then(|s| s.parse().ok()).unwrap_or(0);
            let count: usize = it.next().and_then(|s| s.parse().ok()).unwrap_or(1);
            result
                .entry(c.clone())
                .or_default()
                .extend(start..start + count);
        }
    }
    if untracked {
        for name in git(&["ls-files", "--others", "--exclude-standard"], cwd)
            .unwrap_or_default()
            .lines()
        {
            let p = top.join(name);
            if let (Ok(c), Ok(text)) = (p.canonicalize(), std::fs::read_to_string(&p)) {
                result.insert(c, (1..=text.lines().count().max(1)).collect());
            }
        }
    }
    Ok(result)
}
