//! Output formats: stylish (ESLint-like), JSON, Markdown, SARIF 2.1.0, and
//! the compact feedback block fed back to coding agents by the hooks.

use crate::rules::{RULES, RuleId, Severity, rule};
use crate::{FileReport, Summary, VERSION, rel};
use serde_json::{Value, json};
use std::fmt::Write as _;
use std::path::Path;

pub struct Style {
    on: bool,
}

impl Style {
    pub fn new(on: bool) -> Self {
        Style { on }
    }
    fn paint(&self, code: &str, s: &str) -> String {
        if self.on {
            format!("\x1b[{code}m{s}\x1b[0m")
        } else {
            s.to_string()
        }
    }
    fn red(&self, s: &str) -> String {
        self.paint("31", s)
    }
    fn yellow(&self, s: &str) -> String {
        self.paint("33", s)
    }
    fn green(&self, s: &str) -> String {
        self.paint("32", s)
    }
    fn dim(&self, s: &str) -> String {
        self.paint("2", s)
    }
    fn bold(&self, s: &str) -> String {
        self.paint("1", s)
    }
    fn underline(&self, s: &str) -> String {
        self.paint("4", s)
    }
}

pub fn progress_bar(value: f64, width: usize) -> String {
    let filled = ((value / 100.0) * width as f64).round() as usize;
    format!(
        "{}{}",
        "█".repeat(filled.min(width)),
        "░".repeat(width - filled.min(width))
    )
}

pub struct LinterInsight {
    pub rule: RuleId,
    pub count: usize,
    pub enable: &'static str,
}

/// Existing linter rules that would have prevented what was found, most impactful first.
pub fn linter_insights(summary: &Summary) -> Vec<LinterInsight> {
    let mut v: Vec<LinterInsight> = summary
        .by_rule
        .iter()
        .filter(|(id, _)| !rule(*id).linters.is_empty())
        .map(|(id, n)| LinterInsight {
            rule: *id,
            count: *n,
            enable: rule(*id).linters,
        })
        .collect();
    v.sort_by_key(|i| std::cmp::Reverse(i.count as u32 * rule(i.rule).weight));
    v
}

fn hotspots(reports: &[FileReport]) -> Vec<&FileReport> {
    let mut v: Vec<&FileReport> = reports.iter().filter(|r| !r.findings.is_empty()).collect();
    v.sort_by(|a, b| b.score.total_cmp(&a.score).then(a.path.cmp(&b.path)));
    v.truncate(5);
    v
}

fn category_shares(summary: &Summary) -> Vec<(&'static str, u32)> {
    let total = summary.weighted_points.max(1);
    summary
        .by_category
        .iter()
        .map(|(c, w)| (c.label(), (100 * w + total / 2) / total))
        .collect()
}

pub fn stylish(
    reports: &[FileReport],
    s: &Summary,
    root: &Path,
    quiet: bool,
    st: &Style,
) -> String {
    let mut o = String::new();
    for r in reports {
        let fs: Vec<_> = r
            .findings
            .iter()
            .filter(|f| !quiet || f.severity == Severity::Error)
            .collect();
        if fs.is_empty() {
            continue;
        }
        let _ = writeln!(
            o,
            "\n{}  {}",
            st.underline(&rel(Path::new(&r.path), root)),
            st.dim(&format!("score {:.1}", r.score))
        );
        for f in fs {
            let sev = match f.severity {
                Severity::Error => st.red("error  "),
                Severity::Warning => st.yellow("warning"),
            };
            let _ = writeln!(
                o,
                "  {:>4}:{:<3} {sev}  {}  {}",
                f.line,
                f.col,
                f.message,
                st.dim(&format!("{:?}/{}", f.rule, rule(f.rule).name))
            );
        }
    }
    let total = s.errors + s.warnings;
    o.push('\n');
    if total > 0 {
        let line = format!(
            "✖ {total} problems ({} errors, {} warnings)",
            s.errors, s.warnings
        );
        let _ = writeln!(
            o,
            "{}",
            st.bold(&if s.errors > 0 {
                st.red(&line)
            } else {
                st.yellow(&line)
            })
        );
    } else {
        let _ = writeln!(o, "{}", st.bold(&st.green("✔ No slop found")));
    }
    let paint = |t: &str| {
        if s.score < 25.0 {
            st.green(t)
        } else if s.score < 50.0 {
            st.yellow(t)
        } else {
            st.red(t)
        }
    };
    let _ = writeln!(
        o,
        "\n{} {}  {}",
        st.bold("Slop Score:"),
        paint(&format!("{:.1}/100 ({})", s.score, s.band)),
        paint(&progress_bar(s.score, 30))
    );
    let _ = writeln!(
        o,
        "{}",
        st.dim(&format!(
            "{} files · {} lines of code · {} weighted points",
            s.files, s.loc, s.weighted_points
        ))
    );
    let shares = category_shares(s);
    if !shares.is_empty() {
        let _ = writeln!(o, "\n{}", st.bold("Where the slop is"));
        for (label, pct) in shares {
            let _ = writeln!(
                o,
                "  {label:<20} {pct:>3}%  {}",
                progress_bar(pct as f64, 20)
            );
        }
    }
    let hs = hotspots(reports);
    if !hs.is_empty() {
        let _ = writeln!(o, "\n{}", st.bold("Hotspots"));
        for h in hs {
            let _ = writeln!(
                o,
                "  {:>5.1}  {}  ({} findings)",
                h.score,
                rel(Path::new(&h.path), root),
                h.findings.len()
            );
        }
    }
    let li = linter_insights(s);
    if !li.is_empty() {
        let _ = writeln!(
            o,
            "\n{}",
            st.bold("Linter insights: enable these rules to prevent it")
        );
        for i in li.iter().take(8) {
            let _ = writeln!(
                o,
                "  {:?} {} ×{}  →  {}",
                i.rule,
                rule(i.rule).name,
                i.count,
                i.enable
            );
        }
    }
    o
}

pub fn json_report(reports: &[FileReport], s: &Summary, root: &Path) -> String {
    let files: Vec<Value> = reports
        .iter()
        .map(|r| {
            json!({
                "file": rel(Path::new(&r.path), root),
                "lang": r.lang,
                "score": r.score,
                "loc": r.loc,
                "findings": r.findings.iter().map(|f| json!({
                    "line": f.line, "col": f.col, "rule": format!("{:?}", f.rule), "name": rule(f.rule).name,
                    "severity": f.severity.as_str(), "weight": f.weight, "category": f.category,
                    "message": f.message, "fix": rule(f.rule).fix,
                })).collect::<Vec<_>>(),
            })
        })
        .collect();
    let out = json!({
        "version": VERSION,
        "summary": {
            "score": s.score, "band": s.band, "files": s.files, "loc": s.loc, "errors": s.errors,
            "warnings": s.warnings, "weighted_points": s.weighted_points,
            "by_rule": s.by_rule.iter().map(|(id, n)| (format!("{id:?}"), json!(n))).collect::<serde_json::Map<_, _>>(),
            "by_category": category_shares(s).into_iter().map(|(l, p)| (l.to_string(), json!(p))).collect::<serde_json::Map<_, _>>(),
            "hotspots": hotspots(reports).iter().map(|h| json!({"file": rel(Path::new(&h.path), root), "score": h.score, "findings": h.findings.len()})).collect::<Vec<_>>(),
            "linter_insights": linter_insights(s).iter().map(|i| json!({"rule": format!("{:?}", i.rule), "name": rule(i.rule).name, "count": i.count, "enable": i.enable})).collect::<Vec<_>>(),
        },
        "files": files,
    });
    serde_json::to_string_pretty(&out).unwrap_or_default()
}

pub fn markdown(reports: &[FileReport], s: &Summary, root: &Path) -> String {
    let mut o = format!(
        "## Slop Score: **{:.1}/100** ({})\n\n{} errors · {} warnings · {} files · {} lines\n\n",
        s.score, s.band, s.errors, s.warnings, s.files, s.loc
    );
    let rows: Vec<_> = reports
        .iter()
        .flat_map(|r| r.findings.iter().map(move |f| (r, f)))
        .collect();
    if !rows.is_empty() {
        o.push_str(
            "| File | Line | Severity | Rule | Message |\n| --- | --- | --- | --- | --- |\n",
        );
        for (r, f) in rows.iter().take(100) {
            let _ = writeln!(
                o,
                "| `{}` | {} | {} | {:?} {} | {} |",
                rel(Path::new(&r.path), root),
                f.line,
                f.severity.as_str(),
                f.rule,
                rule(f.rule).name,
                f.message.replace('|', "/")
            );
        }
        if rows.len() > 100 {
            let _ = writeln!(o, "\n…and {} more.", rows.len() - 100);
        }
    }
    let li = linter_insights(s);
    if !li.is_empty() {
        o.push_str("\n**Linter rules worth enabling**\n\n");
        for i in li.iter().take(8) {
            let _ = writeln!(
                o,
                "- {:?} {} ({}): {}",
                i.rule,
                rule(i.rule).name,
                i.count,
                i.enable
            );
        }
    }
    o
}

/// The rule catalogue as JSON (used to generate docs/rules.md).
pub fn rules_json() -> String {
    let v: Vec<Value> = RULES
        .iter()
        .map(|r| {
            json!({
                "id": format!("{:?}", r.id), "name": r.name, "category": r.category.label(),
                "severity": r.severity.as_str(), "weight": r.weight, "langs": r.langs,
                "description": r.description, "fix": r.fix, "linters": r.linters,
            })
        })
        .collect();
    serde_json::to_string_pretty(&v).unwrap_or_default()
}

pub fn sarif(reports: &[FileReport], root: &Path) -> String {
    let rules: Vec<Value> = RULES
        .iter()
        .map(|r| {
            json!({
                "id": format!("{:?}", r.id), "name": r.name,
                "shortDescription": {"text": r.description},
                "help": {"text": r.fix},
                "defaultConfiguration": {"level": r.severity.as_str()},
            })
        })
        .collect();
    let results: Vec<Value> = reports
        .iter()
        .flat_map(|r| r.findings.iter().map(move |f| (r, f)))
        .map(|(r, f)| {
            json!({
                "ruleId": format!("{:?}", f.rule),
                "level": f.severity.as_str(),
                "message": {"text": f.message},
                "locations": [{"physicalLocation": {
                    "artifactLocation": {"uri": rel(Path::new(&r.path), root)},
                    "region": {"startLine": f.line, "startColumn": f.col},
                }}],
            })
        })
        .collect();
    serde_json::to_string_pretty(&json!({
        "$schema": "https://json.schemastore.org/sarif-2.1.0.json",
        "version": "2.1.0",
        "runs": [{
            "tool": {"driver": {"name": "sloplens", "version": VERSION, "informationUri": "https://github.com/giolabs/sloplens", "rules": rules}},
            "results": results,
        }],
    }))
    .unwrap_or_default()
}

/// Compact, actionable list for a coding agent (used by the Claude Code hooks).
pub fn agent_feedback(
    reports: &[FileReport],
    s: &Summary,
    root: &Path,
    only_errors: bool,
) -> String {
    let mut fs: Vec<_> = reports
        .iter()
        .flat_map(|r| r.findings.iter())
        .filter(|f| !only_errors || f.severity == Severity::Error)
        .collect();
    fs.sort_by_key(|f| (f.severity != Severity::Error, std::cmp::Reverse(f.weight)));
    let mut o = format!(
        "sloplens: Slop Score {:.1}/100 ({}). Fix these before continuing:\n",
        s.score, s.band
    );
    for f in fs.iter().take(25) {
        let _ = writeln!(
            o,
            "- {}:{} [{:?} {}] {} → {}",
            rel(Path::new(&f.file), root),
            f.line,
            f.rule,
            rule(f.rule).name,
            f.message,
            rule(f.rule).fix
        );
    }
    if fs.len() > 25 {
        let _ = writeln!(
            o,
            "…and {} more (run sloplens to see everything).",
            fs.len() - 25
        );
    }
    o.push_str("Do not suppress findings or edit tests to lower the score; fix the cause.");
    o
}
