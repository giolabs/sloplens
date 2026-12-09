//! `--format report`: the full Markdown report shown by `/sloplens:review` in
//! Claude Code, with explanations, fixes, linter insights and the CLAUDE.md
//! rules the project is missing.

use crate::report::{category_shares, linter_insights, progress_bar};
use crate::ruledocs::doc;
use crate::rules::{Finding, RuleId, Severity, rule};
use crate::{FileReport, Summary, VERSION, rel, score};
use std::collections::BTreeMap;
use std::path::Path;

/// CLAUDE.md suggestions are capped so the section stays readable.
const MAX_CLAUDE_RULES: usize = 8;

/// Context the report needs beyond the findings.
pub struct ReportCtx<'a> {
    pub root: &'a Path,
    /// Human description of what was scanned, e.g. "changes since `main`".
    pub scope: String,
    pub threshold: f64,
    /// Contents of the project's CLAUDE.md, when there is one.
    pub claude_md: Option<String>,
}

/// Findings grouped by rule, heaviest rule first.
struct Group<'a> {
    id: RuleId,
    findings: Vec<(&'a FileReport, &'a Finding)>,
}

impl Group<'_> {
    fn weight(&self) -> u32 {
        self.findings.iter().map(|(_, f)| f.weight).sum()
    }
}

fn groups(reports: &[FileReport], severity: Severity) -> Vec<Group<'_>> {
    let mut by_rule: BTreeMap<RuleId, Vec<(&FileReport, &Finding)>> = BTreeMap::new();
    for r in reports {
        for f in r.findings.iter().filter(|f| f.severity == severity) {
            by_rule.entry(f.rule).or_default().push((r, f));
        }
    }
    let mut v: Vec<Group> = by_rule.into_iter().map(|(id, findings)| Group { id, findings }).collect();
    v.sort_by_key(|g| std::cmp::Reverse(g.weight()));
    v
}

fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

fn band_marker(band: &str) -> &'static str {
    match band {
        "clean" | "low" => "🟢",
        "moderate" => "🟡",
        "high" => "🟠",
        _ => "🔴",
    }
}

fn header(s: &Summary, ctx: &ReportCtx) -> Vec<String> {
    let bands = [("clean", "0–10"), ("low", "10–25"), ("moderate", "25–50"), ("high", "50–75"), ("critical", "75–100")];
    let mut lines = vec![
        "# 🔍 sloplens report".into(),
        String::new(),
        format!(
            "**Scope:** {} · {} · {} · sloplens {VERSION}",
            ctx.scope,
            plural(s.files, "file", "files"),
            plural(s.loc, "line", "lines")
        ),
        String::new(),
        format!("## Slop Score: {:.1} / 100 · {} {}", s.score, band_marker(s.band), s.band),
        String::new(),
        format!("`{}`", progress_bar(s.score, 30)),
        String::new(),
        format!(
            "*Project threshold: {} · {} and {} · {} weighted points*",
            ctx.threshold,
            plural(s.errors, "error", "errors"),
            plural(s.warnings, "warning", "warnings"),
            s.weighted_points
        ),
        String::new(),
        "| Band | Range | |".into(),
        "| --- | --- | --- |".into(),
    ];
    lines.extend(bands.iter().map(|(b, range)| {
        if *b == s.band {
            format!("| **{b}** | **{range}** | ◀ you are here |")
        } else {
            format!("| {b} | {range} | |")
        }
    }));
    lines
}

fn categories(s: &Summary) -> Vec<String> {
    let mut lines = vec![String::new(), "## Where the slop is".into(), String::new(), "| Category | Share | |".into()];
    lines.push("| --- | --- | --- |".into());
    lines.extend(
        category_shares(s)
            .into_iter()
            .map(|(label, pct)| format!("| {label} | {pct}% | `{}` |", progress_bar(pct as f64, 20))),
    );
    lines
}

fn location(r: &FileReport, f: &Finding, root: &Path) -> String {
    format!("`{}:{}`", rel(Path::new(&r.path), root), f.line)
}

/// The source line a finding points at, trimmed, if the file is readable.
fn source_line(r: &FileReport, f: &Finding) -> Option<String> {
    let text = std::fs::read_to_string(&r.path).ok()?;
    text.lines().nth(f.line.checked_sub(1)?).map(|l| l.trim().to_string()).filter(|l| !l.is_empty())
}

fn fence_for(lang: &str) -> &'static str {
    match lang {
        "py" => "python",
        "rs" => "rust",
        _ => "ts",
    }
}

fn detailed_error(g: &Group, root: &Path) -> Vec<String> {
    let r = rule(g.id);
    let d = doc(g.id);
    let locations: Vec<String> = g.findings.iter().take(6).map(|(rep, f)| location(rep, f, root)).collect();
    let more = g.findings.len().saturating_sub(6);
    let mut lines = vec![
        String::new(),
        format!("### {:?} · {} · {}", g.id, r.name, plural(g.findings.len(), "finding", "findings")),
        String::new(),
        format!("{}{}", locations.join(" · "), if more > 0 { format!(" · and {more} more") } else { String::new() }),
    ];
    if let Some((rep, f)) = g.findings.first()
        && let Some(code) = source_line(rep, f)
    {
        lines.extend([String::new(), format!("```{}", fence_for(rep.lang)), code, "```".into()]);
    }
    lines.extend([String::new(), format!("**Why it matters:** {}", d.why), String::new()]);
    lines.push(format!("**How to fix it:** {}", r.fix));
    if d.runnable {
        lines.extend([String::new(), format!("```{}", d.lang), d.good.to_string(), "```".into()]);
    }
    if !r.linters.is_empty() {
        lines.extend([String::new(), format!("**Prevent it in the editor:** {}", r.linters)]);
    }
    lines.extend([String::new(), "---".into()]);
    lines
}

fn errors_section(reports: &[FileReport], root: &Path) -> Vec<String> {
    let gs = groups(reports, Severity::Error);
    if gs.is_empty() {
        return Vec::new();
    }
    let mut lines = vec![String::new(), "## 🔴 Errors (fail the run)".into()];
    for g in gs.iter().take(3) {
        lines.extend(detailed_error(g, root));
    }
    let rest = &gs[gs.len().min(3)..];
    if !rest.is_empty() {
        let codes: Vec<String> = rest.iter().map(|g| format!("{:?}", g.id)).collect();
        lines.extend([
            String::new(),
            format!(
                "<details><summary>{} more {} ({})</summary>",
                rest.iter().map(|g| g.findings.len()).sum::<usize>(),
                if rest.iter().map(|g| g.findings.len()).sum::<usize>() == 1 { "error" } else { "errors" },
                codes.join(", ")
            ),
            String::new(),
            "| Location | Code | What happened | How to fix it |".into(),
            "| --- | --- | --- | --- |".into(),
        ]);
        for g in rest {
            for (rep, f) in &g.findings {
                let r = rule(g.id);
                let msg = f.message.replace('|', "/");
                lines.push(format!("| {} | {:?} {} | {msg} | {} |", location(rep, f, root), g.id, r.name, r.fix));
            }
        }
        lines.extend([String::new(), "</details>".into()]);
    }
    lines
}

fn warnings_section(reports: &[FileReport], root: &Path) -> Vec<String> {
    let gs = groups(reports, Severity::Warning);
    if gs.is_empty() {
        return Vec::new();
    }
    let mut lines = vec![
        String::new(),
        "## 🟡 Warnings (add to the score)".into(),
        String::new(),
        "| Where | Code | Detail |".into(),
        "| --- | --- | --- |".into(),
    ];
    for g in &gs {
        let wheres: Vec<String> = g.findings.iter().take(4).map(|(rep, f)| location(rep, f, root)).collect();
        let more = g.findings.len().saturating_sub(4);
        let tail = if more > 0 { format!(" +{more}") } else { String::new() };
        let detail = g.findings[0].1.message.replace('|', "/");
        lines.push(format!("| {}{tail} | {:?} {} | {detail} |", wheres.join(", "), g.id, rule(g.id).name));
    }
    lines
}

fn linters_section(s: &Summary) -> Vec<String> {
    let insights = linter_insights(s);
    if insights.is_empty() {
        return Vec::new();
    }
    let mut lines =
        vec![String::new(), "## 🛠 Enable these linter rules so it does not come back".into(), String::new()];
    lines.extend(
        insights.iter().map(|i| format!("- **{:?} {}** ×{} → {}", i.rule, rule(i.rule).name, i.count, i.enable)),
    );
    lines
}

/// CLAUDE.md rules for the codes that fired and the file does not mention yet.
fn claude_md_section(s: &Summary, ctx: &ReportCtx) -> Vec<String> {
    if s.by_rule.is_empty() {
        return Vec::new();
    }
    let existing = ctx.claude_md.as_deref().unwrap_or("");
    let (covered, mut missing): (Vec<_>, Vec<_>) =
        s.by_rule.iter().partition(|(id, _)| existing.contains(&format!("{id:?}")));
    missing.sort_by_key(|(id, n)| std::cmp::Reverse(*n as u32 * rule(*id).weight));
    let mut lines = vec![String::new(), "## 📋 Suggested rules for CLAUDE.md".into(), String::new()];
    if missing.is_empty() {
        lines.push("Your CLAUDE.md already covers every pattern found here.".into());
        return lines;
    }
    lines.push(match ctx.claude_md {
        None => "There is no CLAUDE.md in the project yet. Create one with:".into(),
        Some(_) => format!(
            "Your CLAUDE.md does not cover {} that showed up. Add:",
            plural(missing.len(), "pattern", "patterns")
        ),
    });
    lines.extend([String::new(), "```markdown".into(), "## Code quality (sloplens)".into(), String::new()]);
    for (id, n) in missing.iter().take(MAX_CLAUDE_RULES) {
        let count = if *n > 1 { format!(" · {n} findings") } else { String::new() };
        lines.push(format!("- {} ({id:?}{count})", doc(*id).claude_rule));
    }
    lines.push("```".into());
    if missing.len() > MAX_CLAUDE_RULES {
        let rest: Vec<String> = missing[MAX_CLAUDE_RULES..].iter().map(|(id, _)| format!("{id:?}")).collect();
        lines.extend([
            String::new(),
            format!("The heaviest {MAX_CLAUDE_RULES} are listed. Also missing: {} (`sloplens --explain <code>` has each rule).", rest.join(", ")),
        ]);
    }
    if !covered.is_empty() {
        let codes: Vec<String> = covered.iter().map(|(id, _)| format!("{id:?}")).collect();
        lines.extend([String::new(), format!("**Already covered:** {}.", codes.join(", "))]);
    }
    lines
}

fn next_steps(s: &Summary, ctx: &ReportCtx) -> Vec<String> {
    let mut lines = vec![String::new(), "## ✅ Next steps".into(), String::new()];
    let mut n = 1;
    if s.errors > 0 {
        let warning_points = s.weighted_points - s.error_points;
        let after = score::score(warning_points, s.loc);
        let line = format!(
            "{n}. **Fix the {}** first: the score drops to {after:.1} ({}).",
            plural(s.errors, "error", "errors"),
            score::band(after)
        );
        lines.push(line);
        n += 1;
    }
    if s.score > ctx.threshold || s.warnings > 0 {
        lines.push(format!("{n}. **Then the warnings**, until the score is under the threshold of {}.", ctx.threshold));
        n += 1;
    }
    lines.push(format!("{n}. **Add the CLAUDE.md rules** above so the agent stops writing this slop."));
    lines
}

pub fn report(reports: &[FileReport], s: &Summary, ctx: &ReportCtx) -> String {
    let mut lines = header(s, ctx);
    if s.errors + s.warnings == 0 {
        lines.extend([String::new(), "✔ **No slop found.**".into()]);
        return lines.join("\n") + "\n";
    }
    lines.extend(categories(s));
    lines.extend(errors_section(reports, ctx.root));
    lines.extend(warnings_section(reports, ctx.root));
    lines.extend(linters_section(s));
    lines.extend(claude_md_section(s, ctx));
    lines.extend(next_steps(s, ctx));
    lines.join("\n") + "\n"
}

/// `--explain`: everything about one rule, as Markdown.
pub fn explain(id: RuleId) -> String {
    let r = rule(id);
    let d = doc(id);
    let mut lines = vec![
        format!("# {id:?} · {}", r.name),
        String::new(),
        format!(
            "**{}** · weight {} · {} · {}",
            r.severity.as_str(),
            r.weight,
            r.category.label(),
            r.langs.replace(',', ", ")
        ),
        String::new(),
        r.description.to_string(),
        String::new(),
        format!("**Why it matters:** {}", d.why),
        String::new(),
    ];
    if d.runnable {
        lines.extend([
            "Slop:".into(),
            String::new(),
            format!("```{}", d.lang),
            d.bad.to_string(),
            "```".into(),
            String::new(),
            "Fixed:".into(),
            String::new(),
            format!("```{}", d.lang),
            d.good.to_string(),
            "```".into(),
        ]);
    } else {
        lines.extend([format!("**Slop:** {}", d.bad.trim_start_matches(['#', '/', ' '])), String::new()]);
        lines.push(format!("**Fixed:** {}", d.good.trim_start_matches(['#', '/', ' '])));
    }
    lines.extend([String::new(), format!("**How to fix it:** {}", r.fix)]);
    if !r.linters.is_empty() {
        lines.extend([String::new(), format!("**Prevent it in the editor:** {}", r.linters)]);
    }
    lines.extend([
        String::new(),
        format!("**Rule for CLAUDE.md:** {}", d.claude_rule),
        String::new(),
        format!("Suppress one finding with `// sloplens-ignore-next-line {id:?}` and a reason."),
    ]);
    lines.join("\n") + "\n"
}
