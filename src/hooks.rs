//! Claude Code hook modes. Both read the hook JSON from stdin and answer
//! with `{"decision":"block","reason":...}` on stdout when the agent must fix something.

use crate::config::Config;
use crate::{git, report, run_scan, summarize};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};

/// The hook payload; `Null` when stdin is unreadable or not JSON (the hook then does nothing).
fn read_stdin_json() -> Value {
    let mut s = String::new();
    match std::io::stdin().read_to_string(&mut s) {
        Ok(_) => serde_json::from_str(&s).unwrap_or(Value::Null),
        Err(e) => {
            eprintln!("sloplens: cannot read hook input: {e}");
            Value::Null
        }
    }
}

/// Project config; an invalid file is reported and the defaults are used so the session keeps going.
fn load_config(root: &Path) -> Config {
    Config::load(root, None).unwrap_or_else(|e| {
        eprintln!("sloplens: {e}; using defaults");
        Config::default()
    })
}

fn block(reason: String) {
    println!("{}", json!({"decision": "block", "reason": reason}));
}

/// PostToolUse on Edit|Write|MultiEdit: block only on errors in the edited file.
pub fn post_tool_use(default_root: &Path) -> i32 {
    let input = read_stdin_json();
    let Some(file) = input["tool_input"]["file_path"].as_str().map(PathBuf::from) else {
        return 0;
    };
    if crate::analyze::Lang::from_path(&file.to_string_lossy()).is_none() || !file.exists() {
        return 0;
    }
    let root = input["cwd"].as_str().map(PathBuf::from).unwrap_or_else(|| default_root.to_path_buf());
    let cfg = load_config(&root);
    let reports = run_scan(&[file], &root, &cfg, &None);
    let s = summarize(&reports);
    if s.errors > 0 {
        block(report::agent_feedback(&reports, &s, &root, true));
    }
    0
}

/// Stop: score the whole diff against HEAD (untracked files included) and block
/// while it is above the threshold. A retry that does not improve is let through.
pub fn stop(default_root: &Path, threshold: Option<f64>) -> i32 {
    let input = read_stdin_json();
    let root = input["cwd"]
        .as_str()
        .map(PathBuf::from)
        .or_else(|| std::env::var("CLAUDE_PROJECT_DIR").ok().map(PathBuf::from))
        .unwrap_or_else(|| default_root.to_path_buf());
    if !git::is_repo(&root) {
        return 0;
    }
    let cfg = load_config(&root);
    let threshold = threshold.or(cfg.max_score).unwrap_or(25.0);
    let Ok(added) = git::added_lines(&root, Some("HEAD"), false, true) else {
        return 0;
    };
    let added: HashMap<_, _> = added.into_iter().filter(|(p, l)| p.exists() && !l.is_empty()).collect();
    if added.is_empty() {
        return 0;
    }
    let files: Vec<PathBuf> = added.keys().cloned().collect();
    let reports = run_scan(&files, &root, &cfg, &Some(added));
    let s = summarize(&reports);

    let session = input["session_id"].as_str().unwrap_or("default").replace(['/', '\\', '.'], "_");
    let state = std::env::temp_dir().join(format!("sloplens-{session}.json"));
    let previous = if input["stop_hook_active"].as_bool() == Some(true) {
        std::fs::read_to_string(&state)
            .ok()
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
            .and_then(|v| v["score"].as_f64())
    } else {
        None
    };
    if let Err(e) = std::fs::write(&state, json!({"score": s.score}).to_string()) {
        eprintln!("sloplens: cannot save hook state to {}: {e}", state.display());
    }

    let over = s.score > threshold || s.errors > 0;
    let stalled = previous.is_some_and(|p| s.score >= p);
    if over && !stalled {
        block(format!(
            "The diff is above the slop threshold ({threshold}).\n{}",
            report::agent_feedback(&reports, &s, &root, false)
        ));
    }
    0
}
