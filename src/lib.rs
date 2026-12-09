//! sloplens: a deterministic AI-slop linter with a 0-100 Slop Score for
//! TypeScript/JavaScript and Python.

pub mod analyze;
pub mod config;
pub mod context;
pub mod git;
pub mod hooks;
pub mod report;
pub mod rules;
pub mod score;
pub mod text;

use config::Config;
use context::Context;
use globset::{Glob, GlobSet, GlobSetBuilder};
use regex::Regex;
use rules::{Finding, RuleId, Severity};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

const DEFAULT_EXCLUDE: &[&str] = &[
    "**/node_modules/**",
    "**/dist/**",
    "**/build/**",
    "**/coverage/**",
    "**/.git/**",
    "**/.venv/**",
    "**/venv/**",
    "**/__pycache__/**",
    "**/*.min.js",
    "**/*.d.ts",
    "**/.next/**",
    "**/out/**",
    "**/migrations/**",
    "**/target/**",
];

static RX_TEST_PATH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(\.|_|/)(test|spec)s?\.[jt]sx?$|/__tests__/|/tests?/|/test_[^/]*\.py$|_test\.py$|/conftest\.py$|/e2e/|/fixtures?/").unwrap()
});

/// Rules that are noise in test code (mocks, fixtures, deliberate try/catch).
const TEST_SKIP: &[RuleId] = &[
    RuleId::SL020,
    RuleId::SL021,
    RuleId::SL010,
    RuleId::SL052,
    RuleId::SL060,
    RuleId::SL080,
    RuleId::SL053,
    RuleId::SL051,
    RuleId::SL050,
];

pub fn is_test_path(path: &str) -> bool {
    RX_TEST_PATH.is_match(&path.replace('\\', "/"))
}

pub fn rel(path: &Path, root: &Path) -> String {
    let p = path
        .strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/");
    p.strip_prefix("./").map(str::to_string).unwrap_or(p)
}

pub struct FileReport {
    pub path: String,
    pub lang: &'static str,
    pub loc: usize,
    pub score: f64,
    pub findings: Vec<Finding>,
}

/// Lines to keep per file (diff mode). `None` = keep everything.
pub type LineFilter = Option<HashMap<PathBuf, HashSet<usize>>>;

fn exclude_set(cfg: &Config) -> GlobSet {
    let mut b = GlobSetBuilder::new();
    for p in DEFAULT_EXCLUDE
        .iter()
        .map(|s| s.to_string())
        .chain(cfg.exclude.iter().cloned())
    {
        if let Ok(g) = Glob::new(&p) {
            b.add(g);
        }
        if !p.starts_with("**/")
            && let Ok(g) = Glob::new(&format!("**/{p}"))
        {
            b.add(g);
        }
    }
    b.build().unwrap_or_else(|_| GlobSet::empty())
}

pub fn discover(paths: &[PathBuf], root: &Path, cfg: &Config) -> Vec<PathBuf> {
    let excl = exclude_set(cfg);
    let mut out = Vec::new();
    for p in paths {
        if p.is_file() {
            if analyze::Lang::from_path(&p.to_string_lossy()).is_some() {
                out.push(p.clone());
            }
            continue;
        }
        for e in ignore::WalkBuilder::new(p).hidden(false).build().flatten() {
            let fp = e.path();
            if !e.file_type().is_some_and(|t| t.is_file())
                || analyze::Lang::from_path(&fp.to_string_lossy()).is_none()
            {
                continue;
            }
            if excl.is_match(rel(fp, root)) || excl.is_match(fp) {
                continue;
            }
            out.push(fp.to_path_buf());
        }
    }
    out.sort();
    out.dedup();
    out
}

fn suppressed(lines: &[String], f: &Finding) -> bool {
    let id = format!("{:?}", f.rule);
    let name = rules::rule(f.rule).name;
    let hit = |text: &str, marker: &str| -> bool {
        let Some(pos) = text.find(marker) else {
            return false;
        };
        let rest = text[pos + marker.len()..].trim();
        let codes: Vec<&str> = rest
            .split([',', ' '])
            .filter(|s| !s.is_empty() && !s.starts_with("--") && *s != "*/")
            .collect();
        codes.is_empty()
            || codes
                .iter()
                .any(|c| c.eq_ignore_ascii_case(&id) || *c == name)
    };
    if lines
        .iter()
        .take(5)
        .any(|l| l.contains("sloplens-ignore-file"))
    {
        return true;
    }
    let cur = lines
        .get(f.line.wrapping_sub(1))
        .map(String::as_str)
        .unwrap_or("");
    let prev = if f.line >= 2 {
        lines.get(f.line - 2).map(String::as_str).unwrap_or("")
    } else {
        ""
    };
    hit(cur, "sloplens-ignore-line") || hit(prev, "sloplens-ignore-next-line")
}

pub fn run_scan(
    paths: &[PathBuf],
    root: &Path,
    cfg: &Config,
    filter: &LineFilter,
) -> Vec<FileReport> {
    let mut files = discover(paths, root, cfg);
    if let Some(f) = filter {
        files.retain(|p| {
            p.canonicalize()
                .map(|c| f.contains_key(&c))
                .unwrap_or(false)
        });
    }
    let mut ctx = Context::new(root);
    let mut analyses = BTreeMap::new();
    for f in &files {
        let Ok(src) = std::fs::read_to_string(f) else {
            continue;
        };
        let key = f.to_string_lossy().to_string();
        if let Some(a) = analyze::analyze_file(&key, &src, &mut ctx) {
            analyses.insert(key, a);
        }
    }
    for f in ctx.finalize() {
        if let Some(a) = analyses.get_mut(&f.file) {
            a.findings.push(f);
        }
    }

    let mut reports = Vec::new();
    for (key, a) in analyses {
        let keep_lines = filter.as_ref().and_then(|m| {
            Path::new(&key)
                .canonicalize()
                .ok()
                .and_then(|c| m.get(&c).cloned())
        });
        let is_test = is_test_path(&key);
        let mut seen = HashSet::new();
        let mut kept: Vec<Finding> = Vec::new();
        for mut f in a.findings {
            if cfg.ignored(f.rule)
                || suppressed(&a.lines, &f)
                || (is_test && TEST_SKIP.contains(&f.rule))
            {
                continue;
            }
            if let Some(k) = &keep_lines
                && f.rule != RuleId::SL045
                && !k.contains(&f.line)
            {
                continue;
            }
            if !seen.insert((f.line, f.rule)) {
                continue;
            }
            match cfg.severity_override(f.rule) {
                Some(None) => continue, // "off"
                Some(Some(s)) => f.severity = s,
                None => {}
            }
            if let Some(w) = cfg.weight_override(f.rule) {
                f.weight = w;
            }
            kept.push(f);
        }
        kept.sort_by_key(|f| (f.line, f.col));
        let loc = keep_lines.as_ref().map(|k| k.len().max(1)).unwrap_or(a.loc);
        let score = score::score(kept.iter().map(|f| f.weight).sum(), loc);
        reports.push(FileReport {
            path: key,
            lang: a.lang.short(),
            loc,
            score,
            findings: kept,
        });
    }
    reports
}

pub struct Summary {
    pub score: f64,
    pub band: &'static str,
    pub files: usize,
    pub loc: usize,
    pub errors: usize,
    pub warnings: usize,
    pub weighted_points: u32,
    pub by_rule: Vec<(RuleId, usize)>,
    pub by_category: Vec<(rules::Category, u32)>,
}

pub fn summarize(reports: &[FileReport]) -> Summary {
    let all: Vec<&Finding> = reports.iter().flat_map(|r| &r.findings).collect();
    let loc = reports.iter().map(|r| r.loc).sum();
    let points: u32 = all.iter().map(|f| f.weight).sum();
    let s = score::score(points, loc);
    let mut by_rule: HashMap<RuleId, usize> = HashMap::new();
    let mut by_cat: HashMap<rules::Category, u32> = HashMap::new();
    for f in &all {
        *by_rule.entry(f.rule).or_default() += 1;
        *by_cat.entry(f.category).or_default() += f.weight;
    }
    let mut by_rule: Vec<_> = by_rule.into_iter().collect();
    by_rule.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let mut by_category: Vec<_> = by_cat.into_iter().collect();
    by_category.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    Summary {
        score: s,
        band: score::band(s),
        files: reports.len(),
        loc,
        errors: all.iter().filter(|f| f.severity == Severity::Error).count(),
        warnings: all
            .iter()
            .filter(|f| f.severity == Severity::Warning)
            .count(),
        weighted_points: points,
        by_rule,
        by_category,
    }
}
