use clap::{Parser, ValueEnum};
use sloplens::config::Config;
use sloplens::report::{self, Style};
use sloplens::rules::RULES;
use sloplens::{Summary, git, hooks, run_scan, summarize};
use std::io::IsTerminal;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Clone, Copy, ValueEnum)]
enum Format {
    Stylish,
    Json,
    Markdown,
    Sarif,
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

/// Deterministic AI-slop linter with a 0-100 Slop Score for TypeScript/JavaScript and Python.
#[derive(Parser)]
#[command(name = "sloplens", version, about)]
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
    match cli.hook {
        Some(Hook::PostToolUse) => ExitCode::from(hooks::post_tool_use(&root) as u8),
        Some(Hook::Stop) => ExitCode::from(hooks::stop(&root, cli.max_score) as u8),
        None => match scan(&cli, &root) {
            Ok(code) => code,
            Err(e) => {
                eprintln!("sloplens: {e}");
                ExitCode::from(2)
            }
        },
    }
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

fn scan(cli: &Cli, root: &Path) -> Result<ExitCode, String> {
    let cfg = Config::load(root, cli.config.as_deref())?;
    let filter = if cli.diff.is_some() || cli.staged {
        Some(git::added_lines(root, cli.diff.as_deref(), cli.staged, false)?)
    } else {
        None
    };
    let reports = run_scan(&cli.paths, root, &cfg, &filter);
    let summary = summarize(&reports);
    let out = match cli.format {
        Format::Json => report::json_report(&reports, &summary, root),
        Format::Markdown => report::markdown(&reports, &summary, root),
        Format::Sarif => report::sarif(&reports, root),
        Format::Stylish => {
            let color = !cli.no_color && std::env::var_os("NO_COLOR").is_none() && std::io::stdout().is_terminal();
            report::stylish(&reports, &summary, root, cli.quiet, &Style::new(color))
        }
    };
    println!("{out}");
    Ok(if failed(cli, &cfg, &summary) { ExitCode::FAILURE } else { ExitCode::SUCCESS })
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
