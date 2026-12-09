use clap::{Parser, ValueEnum};
use sloplens::config::Config;
use sloplens::mdreport::{self, ReportCtx};
use sloplens::report::{self, Style};
use sloplens::rules::{RULES, parse_rule};
use sloplens::{FileReport, Summary, baseline, git, hooks, run_scan, saved, summarize};
use std::io::IsTerminal;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Clone, Copy, ValueEnum)]
enum Format {
    Stylish,
    Json,
    Markdown,
    Sarif,
    /// Full Markdown report with explanations, fixes and CLAUDE.md rules
    Report,
}

#[derive(Clone, Copy, ValueEnum, PartialEq)]
enum FailOn {
    Error,
    Warning,
    Never,
}

#[derive(Clone, Copy, ValueEnum)]
enum Hook {
    PostToolUse,
    Stop,
}

const ABOUT: &str = "Deterministic AI-slop linter with a 0-100 Slop Score for TypeScript, JavaScript, Python and Rust.";

const LONG_ABOUT: &str = "\
sloplens finds the code that compiles and passes tests but nobody would write by hand: \
swallowed errors, type escapes, comments that restate the code, stubs, pass-through \
wrappers, duplicated blocks, hallucinated dependencies and chat text left in the source.

Every finding has a code (SL001-SL080). The Slop Score weighs findings per thousand \
lines: 0-10 clean, 10-25 low, 25-50 moderate, 50-75 high, 75-100 critical.";

const AFTER_HELP: &str = "\
Examples:
  sloplens                              scan the current directory
  sloplens --diff origin/main           only lines this branch added
  sloplens --staged --max-score 25      pre-commit gate
  sloplens --format report --save       full report, saved to .sloplens/reports/<branch>.md
  sloplens --explain SL010              what a code means and how to fix it
  sloplens --write-baseline             freeze existing findings; only new slop counts

Docs: https://github.com/giolabs/sloplens · Codes: https://github.com/giolabs/sloplens/blob/main/docs/rules.md";

#[derive(Parser)]
#[command(name = "sloplens", version, about = ABOUT, long_about = LONG_ABOUT, after_help = AFTER_HELP)]
struct Cli {
    /// Files or directories to scan
    #[arg(default_value = ".")]
    paths: Vec<PathBuf>,
    #[arg(long, value_enum, default_value = "stylish")]
    format: Format,
    /// Only report lines added since REF (e.g. origin/main, HEAD)
    #[arg(long, value_name = "REF")]
    diff: Option<String>,
    /// Only report staged lines (pre-commit)
    #[arg(long, conflicts_with = "diff")]
    staged: bool,
    /// Exit 1 when the score is above this value
    #[arg(long)]
    max_score: Option<f64>,
    /// Severity that makes the run fail [default: error]
    #[arg(long, value_enum)]
    fail_on: Option<FailOn>,
    /// Stylish output: errors only
    #[arg(long)]
    quiet: bool,
    /// Path to .sloplens.json
    #[arg(long)]
    config: Option<PathBuf>,
    #[arg(long)]
    no_color: bool,
    /// Also save the full report to .sloplens/reports/<branch>.md (see "reports" in .sloplens.json)
    #[arg(long)]
    save: bool,
    /// Write every current finding to the baseline file, then exit
    #[arg(long, conflicts_with_all = ["diff", "staged"])]
    write_baseline: bool,
    /// Ignore the baseline file for this run
    #[arg(long)]
    no_baseline: bool,
    /// Explain a rule by code or name (e.g. SL010 or swallowed-error), then exit
    #[arg(long, value_name = "RULE")]
    explain: Option<String>,
    /// Claude Code hook mode (reads the hook JSON from stdin)
    #[arg(long, value_enum)]
    hook: Option<Hook>,
    /// Print the rule catalogue
    #[arg(long)]
    list_rules: bool,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let root = project_root(&cli);
    if cli.list_rules {
        print_rules(cli.format);
        return ExitCode::SUCCESS;
    }
    let result = match (&cli.explain, cli.hook) {
        (Some(name), _) => explain(name),
        (None, Some(Hook::PostToolUse)) => Ok(ExitCode::from(hooks::post_tool_use(&root) as u8)),
        (None, Some(Hook::Stop)) => Ok(ExitCode::from(hooks::stop(&root, cli.max_score) as u8)),
        (None, None) => scan(&cli, &root),
    };
    result.unwrap_or_else(|e| {
        eprintln!("sloplens: {e}");
        ExitCode::from(2)
    })
}

/// A single directory argument is the root; otherwise the Claude project dir or the cwd.
fn project_root(cli: &Cli) -> PathBuf {
    let cwd = std::env::var("CLAUDE_PROJECT_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::current_dir().unwrap_or_default());
    match cli.paths.first() {
        Some(p) if cli.paths.len() == 1 && p.is_dir() => p.canonicalize().unwrap_or_else(|_| p.clone()),
        _ => cwd.canonicalize().unwrap_or(cwd),
    }
}

fn print_rules(format: Format) {
    if matches!(format, Format::Json) {
        println!("{}", report::rules_json());
        return;
    }
    for r in RULES {
        let (id, sev) = (format!("{:?}", r.id), r.severity.as_str());
        println!("{id}  {:<24} {sev:<8} w={}  [{}]  {}", r.name, r.weight, r.langs, r.description);
    }
}

fn explain(name: &str) -> Result<ExitCode, String> {
    let id = parse_rule(name).ok_or_else(|| format!("unknown rule \"{name}\"; see `sloplens --list-rules`"))?;
    print!("{}", mdreport::explain(id));
    Ok(ExitCode::SUCCESS)
}

fn scan(cli: &Cli, root: &Path) -> Result<ExitCode, String> {
    let mut cfg = Config::load(root, cli.config.as_deref())?;
    cfg.no_baseline = cli.no_baseline || cli.write_baseline;
    let filter = if cli.diff.is_some() || cli.staged {
        Some(git::added_lines(root, cli.diff.as_deref(), cli.staged, false)?)
    } else {
        None
    };
    let reports = run_scan(&cli.paths, root, &cfg, &filter);
    if cli.write_baseline {
        let path = root.join(cfg.baseline.as_deref().unwrap_or(baseline::DEFAULT_PATH));
        let n = baseline::Baseline::write(&path, &reports, root)?;
        eprintln!("sloplens: froze {n} findings in {}; commit it so CI uses it", path.display());
        return Ok(ExitCode::SUCCESS);
    }
    let summary = summarize(&reports);
    let full_report = || mdreport::report(&reports, &summary, &report_ctx(cli, &cfg, root));
    let out = match cli.format {
        Format::Json => report::json_report(&reports, &summary, root),
        Format::Markdown => report::markdown(&reports, &summary, root),
        Format::Sarif => report::sarif(&reports, root),
        Format::Report => full_report(),
        Format::Stylish => stylish(cli, &reports, &summary, root),
    };
    println!("{out}");
    if cli.save {
        let path = saved::save(root, &cfg, &full_report())?;
        eprintln!("sloplens: report saved to {}", path.display());
    }
    Ok(if failed(cli, &cfg, &summary) { ExitCode::FAILURE } else { ExitCode::SUCCESS })
}

fn stylish(cli: &Cli, reports: &[FileReport], summary: &Summary, root: &Path) -> String {
    let color = !cli.no_color && std::env::var_os("NO_COLOR").is_none() && std::io::stdout().is_terminal();
    report::stylish(reports, summary, root, cli.quiet, &Style::new(color))
}

fn report_ctx<'a>(cli: &Cli, cfg: &Config, root: &'a Path) -> ReportCtx<'a> {
    let scope = match (&cli.diff, cli.staged) {
        (Some(base), _) => format!("changes since `{base}`"),
        (None, true) => "staged changes".into(),
        (None, false) if cli.paths == [PathBuf::from(".")] => "the whole project".into(),
        (None, false) => {
            let paths: Vec<String> = cli.paths.iter().map(|p| format!("`{}`", p.display())).collect();
            paths.join(", ")
        }
    };
    let claude_md = ["CLAUDE.md", ".claude/CLAUDE.md"].iter().find_map(|n| std::fs::read_to_string(root.join(n)).ok());
    ReportCtx { root, scope, threshold: cli.max_score.or(cfg.max_score).unwrap_or(25.0), claude_md }
}

fn failed(cli: &Cli, cfg: &Config, summary: &Summary) -> bool {
    let fail_on = cli.fail_on.unwrap_or(match cfg.fail_on.as_deref() {
        Some("warning") => FailOn::Warning,
        Some("never") => FailOn::Never,
        _ => FailOn::Error,
    });
    let max_score = cli.max_score.or(cfg.max_score);
    (fail_on == FailOn::Error && summary.errors > 0)
        || (fail_on == FailOn::Warning && summary.errors + summary.warnings > 0)
        || max_score.is_some_and(|m| summary.score > m)
}
