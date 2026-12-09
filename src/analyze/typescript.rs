//! TypeScript / JavaScript rules on the tree-sitter-typescript syntax tree.

use super::{FileCtx, Lang, each_node, named_children};
use crate::context::Context;
use crate::rules::{Finding, RuleId};
use crate::text::RX_GENERIC_NAME;
use regex::Regex;
use std::sync::LazyLock;
use tree_sitter::Node;

static RX_LOG_CALL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(console\.(log|error|warn|info|debug)|logger?\.\w+|this\.logger\.\w+)$").unwrap()
});
static RX_NOT_IMPLEMENTED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^(not\s+(yet\s+)?implemented|todo|implement\s+me|method not implemented)")
        .unwrap()
});
static RX_PKG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(@[a-z0-9][\w.-]*/)?[a-z0-9][\w.-]*(/[\w./@-]*)?$").unwrap());
static RX_SIBLING: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(this\.)?[\w$]+$").unwrap());
static RX_ESLINT_BLANKET: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^eslint-disable(-next-line|-line)?\s*$").unwrap());

const FUNCTION_KINDS: &[&str] = &[
    "function_declaration",
    "method_definition",
    "generator_function_declaration",
];

pub fn analyze(fc: &FileCtx, ctx: &mut Context, out: &mut Vec<Finding>) {
    let ts_syntax = Lang::is_typescript_syntax(fc.path);
    for c in &fc.comments {
        let t = c.text.trim();
        if t.starts_with("@ts-ignore") || t.starts_with("@ts-nocheck") {
            out.push(Finding::new(
                fc.path,
                c.line,
                c.col,
                RuleId::SL020,
                format!(
                    "\"{}\" silences the compiler",
                    t.split_whitespace().next().unwrap_or(t)
                ),
            ));
        } else if RX_ESLINT_BLANKET.is_match(t) {
            out.push(Finding::new(
                fc.path,
                c.line,
                c.col,
                RuleId::SL022,
                "eslint-disable without naming the rule",
            ));
        }
    }

    each_node(fc.tree.root_node(), |n| match n.kind() {
        "as_expression" if ts_syntax => as_rules(fc, n, out),
        "type_assertion" if ts_syntax => {
            if n.child_by_field_name("type")
                .or_else(|| named_children(n).into_iter().next())
                .is_some_and(|t| fc.text(t).contains("any"))
            {
                fc.push(
                    out,
                    n,
                    RuleId::SL020,
                    "\"<any>\" cast disables type checking",
                );
            }
        }
        "predefined_type" if ts_syntax && fc.text(n) == "any" && !is_cast_target(n) => {
            fc.push(out, n, RuleId::SL021, "Explicit any type");
        }
        "catch_clause" => catch_rules(fc, n, out),
        "throw_statement" => {
            let txt = fc.text(n);
            if let Some(arg) = txt
                .split_once("Error(")
                .map(|(_, a)| a.trim_start_matches(['\'', '"', '`']))
                && RX_NOT_IMPLEMENTED.is_match(arg)
            {
                fc.push(out, n, RuleId::SL030, "throw 'Not implemented'");
            }
        }
        "debugger_statement" if !fc.is_test => {
            fc.push(out, n, RuleId::SL080, "debugger statement left in")
        }
        "call_expression" => call_rules(fc, n, ctx, out),
        "variable_declarator" => declarator_rules(fc, n, out),
        k if FUNCTION_KINDS.contains(&k) => {
            if let (Some(name), Some(body)) =
                (n.child_by_field_name("name"), n.child_by_field_name("body"))
            {
                function_rules(fc, n, name, body, out);
            }
        }
        "interface_declaration" | "abstract_class_declaration" => {
            if let Some(name) = n.child_by_field_name("name") {
                let nm = fc.text(name);
                let i_prefixed = nm.len() > 2
                    && nm.starts_with('I')
                    && nm.chars().nth(1).is_some_and(|c| c.is_ascii_uppercase());
                if n.kind() == "abstract_class_declaration" || i_prefixed {
                    let (l, c) = fc.at(name);
                    ctx.add_interface(nm, fc.path, l, c);
                }
            }
        }
        "implements_clause" | "extends_clause" => {
            for t in named_children(n) {
                let base = fc
                    .text(t)
                    .split('<')
                    .next()
                    .unwrap_or("")
                    .rsplit('.')
                    .next()
                    .unwrap_or("")
                    .to_string();
                if !base.is_empty() {
                    ctx.add_implementation(&base);
                }
            }
        }
        "import_statement" | "export_statement" => {
            if let Some(src) = n.child_by_field_name("source") {
                check_import(fc, src, ctx, out);
            }
        }
        _ => {}
    });
}

fn is_cast_target(n: Node) -> bool {
    n.parent().is_some_and(|p| p.kind() == "as_expression")
}

fn as_rules(fc: &FileCtx, n: Node, out: &mut Vec<Finding>) {
    let kids = named_children(n);
    let (Some(expr), Some(ty)) = (kids.first(), kids.last()) else {
        return;
    };
    let ty_text = fc.text(*ty);
    if ty_text == "any" {
        fc.push(out, n, RuleId::SL020, "\"as any\" disables type checking");
    } else if expr.kind() == "as_expression"
        && named_children(*expr)
            .last()
            .is_some_and(|t| fc.text(*t) == "unknown")
    {
        fc.push(out, n, RuleId::SL020, "\"as unknown as\" double cast");
    }
}

fn catch_rules(fc: &FileCtx, n: Node, out: &mut Vec<Finding>) {
    let Some(body) = n.child_by_field_name("body") else {
        return;
    };
    let mut c = body.walk();
    let all: Vec<Node> = body.named_children(&mut c).collect();
    let stmts: Vec<Node> = all
        .iter()
        .copied()
        .filter(|s| s.kind() != "comment")
        .collect();
    if stmts.is_empty() {
        if all.is_empty() && !fc.is_test {
            fc.push(out, n, RuleId::SL010, "Empty catch");
        }
        return;
    }
    let log_only = stmts.iter().all(|s| {
        s.kind() == "expression_statement"
            && named_children(*s).first().is_some_and(|call| {
                call.kind() == "call_expression"
                    && call
                        .child_by_field_name("function")
                        .is_some_and(|f| RX_LOG_CALL.is_match(fc.text(f)))
            })
    });
    if log_only && !fc.is_test {
        fc.push(out, n, RuleId::SL010, "catch only logs and carries on");
    }
}

fn call_rules(fc: &FileCtx, n: Node, ctx: &mut Context, out: &mut Vec<Finding>) {
    let Some(f) = n.child_by_field_name("function") else {
        return;
    };
    let ft = fc.text(f);
    if ft == "console.log" && !fc.is_test {
        fc.push(out, n, RuleId::SL080, "console.log left in");
    }
    if (ft == "require" || f.kind() == "import")
        && let Some(arg) = n
            .child_by_field_name("arguments")
            .and_then(|a| named_children(a).into_iter().next())
        && arg.kind() == "string"
    {
        check_import(fc, arg, ctx, out);
    }
}

fn check_import(fc: &FileCtx, src: Node, ctx: &mut Context, out: &mut Vec<Finding>) {
    let spec = fc.text(src).trim_matches(|c| matches!(c, '\'' | '"' | '`'));
    if spec.starts_with(['.', '/']) || spec.contains(':') || !RX_PKG.is_match(spec) {
        return;
    }
    if let Some(pkg) = ctx.ts_import_missing(fc.path, spec) {
        fc.push(
            out,
            src,
            RuleId::SL070,
            format!("\"{pkg}\" is not in package.json"),
        );
    }
}

fn declarator_rules(fc: &FileCtx, n: Node, out: &mut Vec<Finding>) {
    let Some(name) = n.child_by_field_name("name") else {
        return;
    };
    let nm = fc.text(name);
    match n.child_by_field_name("value") {
        Some(v)
            if matches!(
                v.kind(),
                "arrow_function" | "function_expression" | "function"
            ) =>
        {
            if let Some(body) = v.child_by_field_name("body") {
                function_rules(fc, v, name, body, out);
            }
        }
        _ => {
            if name.kind() == "identifier"
                && RX_GENERIC_NAME.is_match(nm)
                && !matches!(nm, "data" | "result" | "value")
            {
                fc.push(out, name, RuleId::SL052, format!("Filler name \"{nm}\""));
            }
        }
    }
}

fn param_names(fc: &FileCtx, func: Node) -> Option<Vec<String>> {
    let ps = func
        .child_by_field_name("parameters")
        .or_else(|| func.child_by_field_name("parameter"))?;
    if ps.kind() == "identifier" {
        return Some(vec![fc.text(ps).to_string()]);
    }
    let mut out = Vec::new();
    for p in named_children(ps) {
        match p.kind() {
            "required_parameter" | "optional_parameter" => {
                let pat = p.child_by_field_name("pattern")?;
                if pat.kind() != "identifier" {
                    return None;
                }
                out.push(fc.text(pat).to_string());
            }
            "identifier" => out.push(fc.text(p).to_string()),
            _ => return None,
        }
    }
    Some(out)
}

fn function_rules(fc: &FileCtx, func: Node, name: Node, body: Node, out: &mut Vec<Finding>) {
    let nm = fc.text(name);
    if nm == "constructor" {
        return;
    }
    let len = body.end_position().row - body.start_position().row;
    if len > 60 && !fc.is_test {
        fc.push(
            out,
            name,
            RuleId::SL053,
            format!("\"{nm}\" is {len} lines long"),
        );
    }
    if RX_GENERIC_NAME.is_match(nm) {
        fc.push(out, name, RuleId::SL052, format!("Filler name \"{nm}\""));
    }
    if fc.is_test {
        return;
    }
    let type_guard = func
        .child_by_field_name("return_type")
        .is_some_and(|r| fc.text(r).contains(" is "));
    let Some(params) = param_names(fc, func) else {
        return;
    };
    if params.is_empty() || type_guard {
        return;
    }
    // body: `{ return f(a, b); }` or arrow expression body `f(a, b)`
    let mut expr = if body.kind() == "statement_block" {
        let stmts = named_children(body);
        match stmts.as_slice() {
            [s] if s.kind() == "return_statement" => named_children(*s).into_iter().next(),
            _ => None,
        }
    } else {
        Some(body)
    };
    if let Some(e) = expr.filter(|e| e.kind() == "await_expression") {
        expr = named_children(e).into_iter().next();
    }
    let Some(call) = expr.filter(|e| e.kind() == "call_expression") else {
        return;
    };
    let inner = call
        .child_by_field_name("function")
        .map(|f| fc.text(f))
        .unwrap_or("");
    let args = call
        .child_by_field_name("arguments")
        .map(named_children)
        .unwrap_or_default();
    let names: Vec<&str> = args.iter().map(|a| fc.text(*a)).collect();
    if args.iter().all(|a| a.kind() == "identifier")
        && names == params.iter().map(String::as_str).collect::<Vec<_>>()
        && RX_SIBLING.is_match(inner)
        && inner.rsplit('.').next() != Some(nm)
    {
        fc.push(
            out,
            name,
            RuleId::SL050,
            format!("\"{nm}\" only forwards to \"{inner}\""),
        );
    }
}
