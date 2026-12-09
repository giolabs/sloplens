//! Rust rules on the tree-sitter-rust syntax tree.

use super::{FileCtx, each_node, named_children};
use crate::context::Context;
use crate::rules::{Finding, RuleId};
use crate::text::RX_GENERIC_NAME;
use regex::Regex;
use std::collections::HashSet;
use std::sync::LazyLock;
use tree_sitter::Node;

static RX_LET_UNDERSCORE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^let\s+_\s*(:[^=]*)?=").unwrap());
static RX_ERR_PATTERN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^Err\s*\(").unwrap());
static RX_BROAD_ALLOW: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"allow\s*\(\s*(warnings|unused|clippy::all|clippy::pedantic|clippy::restriction|clippy::nursery)\s*[,)]",
    )
    .unwrap()
});
static RX_NOT_IMPLEMENTED: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)^panic!\s*\(\s*"(not\s+(yet\s+)?implemented|todo)"#).unwrap());
static RX_SIBLING: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^((self|Self)(\.|::))?\w+$").unwrap());

pub fn analyze(fc: &FileCtx, ctx: &mut Context, out: &mut Vec<Finding>) {
    let mut local_mods = HashSet::new();
    each_node(fc.tree.root_node(), |n| {
        if matches!(n.kind(), "mod_item" | "extern_crate_declaration")
            && let Some(name) = n.child_by_field_name("name").or_else(|| n.child_by_field_name("alias"))
        {
            local_mods.insert(fc.text(name).to_string());
        }
    });
    each_node(fc.tree.root_node(), |n| match n.kind() {
        "let_declaration" => let_rules(fc, n, out),
        "expression_statement" => discarded_ok(fc, n, out),
        "match_arm" => empty_err_arm(fc, n, out),
        "if_expression" => empty_if_let_err(fc, n, out),
        "unsafe_block" => unsafe_rules(fc, n, out),
        "attribute_item" | "inner_attribute_item" => attribute_rules(fc, n, out),
        "macro_invocation" => macro_rules(fc, n, out),
        "function_item" => function_rules(fc, n, out),
        "trait_item" => {
            if let Some(name) = n.child_by_field_name("name") {
                let (l, c) = fc.at(name);
                ctx.add_interface(fc.text(name), fc.path, l, c);
            }
        }
        "impl_item" => {
            if let Some(t) = n.child_by_field_name("trait") {
                ctx.add_implementation(last_segment(fc.text(t)));
            }
        }
        "use_declaration" => use_rules(fc, n, ctx, &local_mods, out),
        _ => {}
    });
}

fn last_segment(path: &str) -> &str {
    let base = path.split('<').next().unwrap_or(path);
    base.rsplit("::").next().unwrap_or(base)
}

/// A line comment on the same line or the line above explains the decision.
fn has_reason(fc: &FileCtx, n: Node) -> bool {
    let line = n.start_position().row + 1;
    fc.comments.iter().any(|c| {
        let t = c.text.trim();
        (c.line == line || c.line + 1 == line)
            && !t.is_empty()
            && !crate::text::RX_NARRATIVE.is_match(t)
            && !crate::text::RX_HEDGE.is_match(t)
    })
}

fn let_rules(fc: &FileCtx, n: Node, out: &mut Vec<Finding>) {
    let text = fc.text(n);
    if RX_LET_UNDERSCORE.is_match(text) {
        let value_is_call = n.child_by_field_name("value").is_some_and(|v| {
            matches!(v.kind(), "call_expression" | "macro_invocation" | "await_expression" | "try_expression")
        });
        if value_is_call && !has_reason(fc, n) {
            fc.push(out, n, RuleId::SL010, "Result discarded with `let _ =`");
        }
        return;
    }
    if let Some(p) = n.child_by_field_name("pattern").filter(|p| p.kind() == "identifier") {
        let name = fc.text(p);
        if RX_GENERIC_NAME.is_match(name) && !matches!(name, "data" | "result" | "value") {
            fc.push(out, p, RuleId::SL052, format!("Filler name \"{name}\""));
        }
    }
}

/// `something().ok();` as a statement throws the error away.
fn discarded_ok(fc: &FileCtx, n: Node, out: &mut Vec<Finding>) {
    let Some(call) = named_children(n).into_iter().next().filter(|c| c.kind() == "call_expression") else {
        return;
    };
    let is_ok = call
        .child_by_field_name("function")
        .filter(|f| f.kind() == "field_expression")
        .and_then(|f| f.child_by_field_name("field"))
        .is_some_and(|field| fc.text(field) == "ok");
    if is_ok && !has_reason(fc, n) {
        fc.push(out, n, RuleId::SL010, "`.ok()` discards the error");
    }
}

fn is_empty_value(fc: &FileCtx, v: Node) -> bool {
    let t = fc.text(v).trim();
    t == "()"
        || (v.kind() == "block"
            && named_children(v).is_empty()
            && t.trim_matches(|c: char| c == '{' || c == '}' || c.is_whitespace()).is_empty())
}

fn empty_err_arm(fc: &FileCtx, n: Node, out: &mut Vec<Finding>) {
    let (Some(pat), Some(val)) = (n.child_by_field_name("pattern"), n.child_by_field_name("value")) else {
        return;
    };
    if RX_ERR_PATTERN.is_match(fc.text(pat).trim()) && is_empty_value(fc, val) && !has_reason(fc, n) {
        fc.push(out, n, RuleId::SL010, "`Err(_) => {}` swallows the error");
    }
}

fn empty_if_let_err(fc: &FileCtx, n: Node, out: &mut Vec<Finding>) {
    let Some(cond) = n.child_by_field_name("condition").filter(|c| c.kind() == "let_condition") else {
        return;
    };
    let is_err = cond.child_by_field_name("pattern").is_some_and(|p| RX_ERR_PATTERN.is_match(fc.text(p).trim()));
    let empty = n.child_by_field_name("consequence").is_some_and(|b| is_empty_value(fc, b));
    if is_err && empty && !has_reason(fc, n) {
        fc.push(out, n, RuleId::SL010, "`if let Err(_) = ... {}` swallows the error");
    }
}

fn unsafe_rules(fc: &FileCtx, n: Node, out: &mut Vec<Finding>) {
    let line = n.start_position().row + 1;
    let documented = fc.comments.iter().any(|c| c.line + 3 >= line && c.line <= line && c.text.contains("SAFETY"));
    if !documented {
        fc.push(out, n, RuleId::SL020, "unsafe block without a `// SAFETY:` comment");
    }
}

fn attribute_rules(fc: &FileCtx, n: Node, out: &mut Vec<Finding>) {
    let text = fc.text(n);
    let crate_wide = n.kind() == "inner_attribute_item"
        && text.contains("allow(")
        && n.parent().is_some_and(|p| p.kind() == "source_file");
    if crate_wide || RX_BROAD_ALLOW.is_match(text) {
        fc.push(out, n, RuleId::SL022, format!("Broad lint suppression \"{}\"", text.trim()));
    }
}

fn macro_rules(fc: &FileCtx, n: Node, out: &mut Vec<Finding>) {
    let Some(name) = n.child_by_field_name("macro").map(|m| fc.text(m)) else {
        return;
    };
    match name {
        "todo" | "unimplemented" => fc.push(out, n, RuleId::SL030, format!("{name}!() left in")),
        "dbg" if !fc.is_test => fc.push(out, n, RuleId::SL080, "dbg!() left in"),
        "panic" if RX_NOT_IMPLEMENTED.is_match(fc.text(n)) => {
            fc.push(out, n, RuleId::SL030, "panic!(\"not implemented\")")
        }
        _ => {}
    }
}

fn param_names(fc: &FileCtx, f: Node) -> Option<Vec<String>> {
    let mut names = Vec::new();
    for p in named_children(f.child_by_field_name("parameters")?) {
        match p.kind() {
            "self_parameter" => {}
            "parameter" => {
                let pat = p.child_by_field_name("pattern")?;
                if pat.kind() != "identifier" {
                    return None;
                }
                names.push(fc.text(pat).to_string());
            }
            _ => return None,
        }
    }
    Some(names)
}

/// The single call a body evaluates to: `{ g(a) }` or `{ return g(a); }`.
fn sole_call(body: Node) -> Option<Node> {
    let stmts = named_children(body);
    let [only] = stmts.as_slice() else {
        return None;
    };
    let expr = match only.kind() {
        "expression_statement" | "return_expression" => named_children(*only).into_iter().next()?,
        _ => *only,
    };
    let expr = if expr.kind() == "return_expression" { named_children(expr).into_iter().next()? } else { expr };
    (expr.kind() == "call_expression").then_some(expr)
}

fn function_rules(fc: &FileCtx, n: Node, out: &mut Vec<Finding>) {
    let (Some(name_node), Some(body)) = (n.child_by_field_name("name"), n.child_by_field_name("body")) else {
        return;
    };
    let name = fc.text(name_node);
    let len = body.end_position().row - body.start_position().row;
    if len > 60 {
        fc.push(out, name_node, RuleId::SL053, format!("\"{name}\" is {len} lines long"));
    }
    if RX_GENERIC_NAME.is_match(name) {
        fc.push(out, name_node, RuleId::SL052, format!("Filler name \"{name}\""));
    }
    let Some(params) = param_names(fc, n).filter(|p| !p.is_empty()) else {
        return;
    };
    let Some(call) = sole_call(body) else { return };
    let inner = call.child_by_field_name("function").map(|f| fc.text(f)).unwrap_or("");
    let args = call.child_by_field_name("arguments").map(named_children).unwrap_or_default();
    let forwarded: Vec<&str> = args.iter().map(|a| fc.text(*a)).collect();
    let same_args = args.iter().all(|a| a.kind() == "identifier")
        && forwarded == params.iter().map(String::as_str).collect::<Vec<_>>();
    if same_args && RX_SIBLING.is_match(inner) && last_segment(inner).rsplit('.').next() != Some(name) {
        fc.push(out, name_node, RuleId::SL050, format!("\"{name}\" only forwards to \"{inner}\""));
    }
}

fn use_rules(fc: &FileCtx, n: Node, ctx: &mut Context, local_mods: &HashSet<String>, out: &mut Vec<Finding>) {
    let Some(arg) = n.child_by_field_name("argument") else {
        return;
    };
    let text = fc.text(arg).trim_start_matches("::");
    let first = text.split(['{', ':', ' ']).next().unwrap_or("").trim();
    if first.is_empty() {
        return;
    }
    if ctx.rust_crate_missing(fc.path, first, local_mods) {
        fc.push(out, n, RuleId::SL070, format!("\"{first}\" is not a dependency in Cargo.toml"));
    }
}

/// Line ranges of `#[cfg(test)]` modules and `#[test]` functions.
pub fn test_ranges(fc: &FileCtx) -> Vec<(usize, usize)> {
    let mut ranges = Vec::new();
    each_node(fc.tree.root_node(), |n| {
        if n.kind() != "attribute_item" {
            return;
        }
        let attr = fc.text(n);
        let is_test_attr = attr.contains("cfg(test)") || attr == "#[test]" || attr.ends_with("::test]");
        if !is_test_attr {
            return;
        }
        let mut next = n.next_named_sibling();
        while let Some(s) = next.filter(|s| matches!(s.kind(), "attribute_item" | "line_comment" | "block_comment")) {
            next = s.next_named_sibling();
        }
        if let Some(item) = next {
            ranges.push((item.start_position().row + 1, item.end_position().row + 1));
        }
    });
    ranges
}
