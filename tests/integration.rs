use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

/// Copy a fixture into a fresh temp dir: fixture paths contain "/fixtures/",
/// which sloplens treats as test code, so they must be scanned from elsewhere.
fn workspace(fixture: &str) -> PathBuf {
    let dst = std::env::temp_dir().join(format!(
        "sloplens-it-{}-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst),
        fixture
    ));
    let _ = std::fs::remove_dir_all(&dst);
    copy_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(fixture), &dst);
    dst
}

fn copy_dir(src: &Path, dst: &Path) {
    std::fs::create_dir_all(dst).unwrap();
    for e in std::fs::read_dir(src).unwrap().flatten() {
        let to = dst.join(e.file_name());
        if e.path().is_dir() {
            copy_dir(&e.path(), &to);
        } else {
            std::fs::copy(e.path(), to).unwrap();
        }
    }
}

fn sloplens(args: &[&str], cwd: &Path, stdin: Option<&str>) -> (i32, String) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_sloplens"));
    cmd.args(args).current_dir(cwd).env_remove("CLAUDE_PROJECT_DIR").stdout(Stdio::piped()).stdin(Stdio::piped());
    let mut child = cmd.spawn().unwrap();
    if let Some(input) = stdin {
        use std::io::Write;
        child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    } else {
        drop(child.stdin.take());
    }
    let out = child.wait_with_output().unwrap();
    (out.status.code().unwrap_or(-1), String::from_utf8_lossy(&out.stdout).into_owned())
}

fn scan_json(dir: &Path) -> (i32, Value) {
    let (code, out) = sloplens(&[".", "--format", "json"], dir, None);
    (code, serde_json::from_str(&out).expect("valid JSON output"))
}

fn rules_hit(v: &Value) -> Vec<String> {
    let mut r: Vec<String> = v["files"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|f| f["findings"].as_array().unwrap().iter().map(|x| x["rule"].as_str().unwrap().to_string()))
        .collect();
    r.sort();
    r.dedup();
    r
}

fn git(dir: &Path, args: &[&str]) {
    let ok = Command::new("git")
        .args(["-c", "user.email=t@t", "-c", "user.name=t", "-c", "commit.gpgsign=false"])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap()
        .status
        .success();
    assert!(ok, "git {args:?} failed");
}

#[test]
fn sloppy_typescript_is_critical_and_fails() {
    let dir = workspace("ts-sloppy");
    let (code, v) = scan_json(&dir);
    assert_eq!(code, 1);
    assert_eq!(v["summary"]["band"], "critical");
    let hit = rules_hit(&v);
    for r in [
        "SL001", "SL002", "SL004", "SL010", "SL020", "SL021", "SL030", "SL040", "SL041", "SL042", "SL044", "SL050",
        "SL051", "SL052", "SL070", "SL080",
    ] {
        assert!(hit.contains(&r.to_string()), "expected {r} in {hit:?}");
    }
}

#[test]
fn sloppy_python_is_high_or_worse() {
    let dir = workspace("py-sloppy");
    let (code, v) = scan_json(&dir);
    assert_eq!(code, 1);
    assert!(v["summary"]["score"].as_f64().unwrap() >= 50.0);
    let hit = rules_hit(&v);
    for r in
        ["SL010", "SL011", "SL021", "SL030", "SL040", "SL041", "SL043", "SL050", "SL051", "SL052", "SL054", "SL070"]
    {
        assert!(hit.contains(&r.to_string()), "expected {r} in {hit:?}");
    }
}

#[test]
fn sloppy_rust_is_critical() {
    let dir = workspace("rs-sloppy");
    let (code, v) = scan_json(&dir);
    assert_eq!(code, 1);
    assert_eq!(v["summary"]["band"], "critical");
    let hit = rules_hit(&v);
    for r in [
        "SL001", "SL002", "SL004", "SL010", "SL020", "SL022", "SL030", "SL040", "SL041", "SL042", "SL050", "SL051",
        "SL052", "SL070", "SL080",
    ] {
        assert!(hit.contains(&r.to_string()), "expected {r} in {hit:?}");
    }
}

#[test]
fn clean_projects_score_zero() {
    for f in ["ts-clean", "py-clean", "rs-clean"] {
        let dir = workspace(f);
        let (code, v) = scan_json(&dir);
        assert_eq!(code, 0, "{f}");
        assert_eq!(v["summary"]["score"].as_f64(), Some(0.0), "{f}: {:?}", v["summary"]);
    }
}

#[test]
fn markdown_fence_is_reported() {
    let dir = workspace("py-clean");
    let file = dir.join("app/service.py");
    let src = std::fs::read_to_string(&file).unwrap();
    std::fs::write(&file, format!("```python\n{src}")).unwrap();
    let (_, v) = scan_json(&dir);
    assert!(rules_hit(&v).contains(&"SL003".to_string()));
}

#[test]
fn suppression_comment_hides_a_finding() {
    let dir = workspace("ts-clean");
    let file = dir.join("src/order.service.ts");
    let src = std::fs::read_to_string(&file).unwrap();
    std::fs::write(&file, format!("{src}\n// sloplens-ignore-next-line SL010\ntry {{ go(); }} catch (e) {{}}\n"))
        .unwrap();
    let (code, v) = scan_json(&dir);
    assert_eq!(code, 0, "{v}");
}

#[test]
fn config_can_turn_a_rule_off() {
    let dir = workspace("py-sloppy");
    std::fs::write(dir.join(".sloplens.json"), r#"{"severity": {"bare-except": "off"}, "ignore": ["SL070"]}"#).unwrap();
    let (_, v) = scan_json(&dir);
    let hit = rules_hit(&v);
    assert!(!hit.contains(&"SL011".to_string()) && !hit.contains(&"SL070".to_string()), "{hit:?}");
}

#[test]
fn diff_mode_only_reports_added_lines() {
    let dir = workspace("ts-sloppy");
    git(&dir, &["init", "-q"]);
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-qm", "base"]);
    let file = dir.join("src/order.service.ts");
    let mut src = std::fs::read_to_string(&file).unwrap();
    src.push_str("\nexport function late(x: number) {\n  try {\n    run(x);\n  } catch (err) {}\n}\n");
    std::fs::write(&file, src).unwrap();
    let (code, out) = sloplens(&["--diff", "HEAD", "--format", "json"], &dir, None);
    let v: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(code, 1);
    let findings = v["files"][0]["findings"].as_array().unwrap();
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0]["rule"], "SL010");
}

#[test]
fn post_tool_use_hook_blocks_on_errors() {
    let dir = workspace("ts-sloppy");
    let file = dir.join("src/order.service.ts");
    let input = serde_json::json!({"tool_name": "Edit", "tool_input": {"file_path": file}, "cwd": dir}).to_string();
    let (code, out) = sloplens(&["--hook", "post-tool-use"], &dir, Some(&input));
    assert_eq!(code, 0);
    let v: Value = serde_json::from_str(out.trim()).unwrap();
    assert_eq!(v["decision"], "block");
    assert!(v["reason"].as_str().unwrap().contains("SL010"));

    let clean = workspace("ts-clean");
    let file = clean.join("src/order.service.ts");
    let input = serde_json::json!({"tool_input": {"file_path": file}, "cwd": clean}).to_string();
    let (_, out) = sloplens(&["--hook", "post-tool-use"], &clean, Some(&input));
    assert!(out.trim().is_empty(), "clean file must not block: {out}");
}

#[test]
fn stop_hook_blocks_then_lets_a_stalled_retry_through() {
    let dir = workspace("ts-clean");
    git(&dir, &["init", "-q"]);
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-qm", "base"]);
    std::fs::write(
        dir.join("src/new.ts"),
        "// Now we save it\nexport function processData(d: any) {\n  try { save(d as any); } catch (e) {}\n}\n",
    )
    .unwrap();
    let session = format!("it-{}", std::process::id());
    let first = serde_json::json!({"session_id": session, "cwd": dir, "stop_hook_active": false}).to_string();
    let (_, out) = sloplens(&["--hook", "stop"], &dir, Some(&first));
    assert!(out.contains("\"block\""), "first stop must block: {out}");
    let retry = serde_json::json!({"session_id": session, "cwd": dir, "stop_hook_active": true}).to_string();
    let (_, out) = sloplens(&["--hook", "stop"], &dir, Some(&retry));
    assert!(out.trim().is_empty(), "a retry with no progress must be let through: {out}");
}

#[test]
fn sarif_output_is_valid_shape() {
    let dir = workspace("py-sloppy");
    let (_, out) = sloplens(&[".", "--format", "sarif"], &dir, None);
    let v: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["version"], "2.1.0");
    assert!(!v["runs"][0]["results"].as_array().unwrap().is_empty());
}

#[test]
fn report_format_has_every_section_and_saves_per_branch() {
    let dir = workspace("ts-sloppy");
    git(&dir, &["init", "-q"]);
    git(&dir, &["checkout", "-q", "-b", "feature/login"]);
    std::fs::write(dir.join("CLAUDE.md"), "# Rules\n\n- Every TODO references a ticket. (SL043)\n").unwrap();
    let (code, out) = sloplens(&[".", "--format", "report", "--save"], &dir, None);
    assert_eq!(code, 1);
    for section in [
        "# 🔍 sloplens report",
        "## Slop Score:",
        "## Where the slop is",
        "## 🔴 Errors",
        "**Why it matters:**",
        "## 🟡 Warnings",
        "## 🛠 Enable these linter rules",
        "## 📋 Suggested rules for CLAUDE.md",
        "## ✅ Next steps",
    ] {
        assert!(out.contains(section), "missing {section}");
    }
    let saved = dir.join(".sloplens/reports/feature-login.md");
    assert_eq!(std::fs::read_to_string(&saved).unwrap().trim(), out.trim());
    assert_eq!(std::fs::read_to_string(dir.join(".sloplens/.gitignore")).unwrap().lines().last(), Some("*"));
}

#[test]
fn claude_md_rules_skip_codes_already_mentioned() {
    let dir = workspace("rs-sloppy");
    std::fs::write(dir.join("CLAUDE.md"), "- Never swallow errors (SL010).\n").unwrap();
    let (_, out) = sloplens(&[".", "--format", "report"], &dir, None);
    let section = out.split("## 📋 Suggested rules for CLAUDE.md").nth(1).unwrap();
    assert!(section.contains("**Already covered:** SL010."), "{section}");
    assert!(!section.split("```").nth(1).unwrap().contains("(SL010"), "{section}");
}

#[test]
fn baseline_freezes_existing_findings() {
    let dir = workspace("py-sloppy");
    let (code, _) = sloplens(&["--write-baseline"], &dir, None);
    assert_eq!(code, 0);
    assert!(dir.join(".sloplens-baseline.json").exists());
    let (code, v) = scan_json(&dir);
    assert_eq!(code, 0, "{v}");
    assert_eq!(v["summary"]["score"].as_f64(), Some(0.0));
    let file = dir.join("app/service.py");
    let src = std::fs::read_to_string(&file).unwrap();
    std::fs::write(&file, format!("{src}\n\ndef later():\n    try:\n        run()\n    except:\n        pass\n"))
        .unwrap();
    let hit = rules_hit(&scan_json(&dir).1);
    assert!(hit.contains(&"SL011".to_string()), "new slop must still count: {hit:?}");
    let (_, out) = sloplens(&[".", "--format", "json", "--no-baseline"], &dir, None);
    let all: Value = serde_json::from_str(&out).unwrap();
    assert!(all["summary"]["errors"].as_u64().unwrap() > 3);
}

#[test]
fn explain_prints_a_rule_and_rejects_unknown_codes() {
    let dir = workspace("ts-clean");
    let (code, out) = sloplens(&["--explain", "swallowed-error"], &dir, None);
    assert_eq!(code, 0);
    assert!(out.starts_with("# SL010 · swallowed-error"));
    assert!(out.contains("**Rule for CLAUDE.md:**"));
    let (code, _) = sloplens(&["--explain", "SL999"], &dir, None);
    assert_eq!(code, 2);
}
