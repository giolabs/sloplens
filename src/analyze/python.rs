//! Python rules on the tree-sitter-python syntax tree.

use super::{FileCtx, ancestors, each_node, named_children};
use crate::context::Context;
use crate::rules::{Finding, RuleId};
use crate::text::RX_GENERIC_NAME;
use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;
use tree_sitter::Node;

static LOG_CALL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(print|logging\.\w+|logger\.\w+|log\.\w+|self\.logger\.\w+|self\.log\.\w+|warnings\.warn)$").unwrap()
});
static RX_NOT_ISINSTANCE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^not\s+isinstance\(\s*(\w+)\s*,\s*([\w.]+)").unwrap());
static RX_IS_NONE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\w+)\s+(is|==)\s+None$").unwrap());
static RX_OPTIONALISH: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"Optional|None|Any|Union|object|\|").unwrap());
static RX_BLANKET: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(type:\s*ignore|noqa)\s*$").unwrap());
static RX_SIBLING: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^((self|cls)\.)?\w+$").unwrap());

pub fn analyze(fc: &FileCtx, ctx: &mut Context, out: &mut Vec<Finding>) {
    for c in &fc.comments {
        let t = c.text.trim();
        if RX_BLANKET.is_match(t) {
            out.push(Finding::new(
                fc.path,
                c.line,
                c.col,
                RuleId::SL022,
                format!("\"# {t}\" without a rule code"),
            ));
        }
    }

    each_node(fc.tree.root_node(), |n| match n.kind() {
        "except_clause" => except_rules(fc, n, out),
        "function_definition" => function_rules(fc, n, out),
        "class_definition" => class_facts(fc, n, ctx),
        "assignment" => {
            if let Some(left) = n.child_by_field_name("left") {
                let name = fc.text(left);
                if left.kind() == "identifier"
                    && RX_GENERIC_NAME.is_match(name)
                    && !matches!(name, "data" | "result" | "value")
                {
                    fc.push(out, left, RuleId::SL052, format!("Filler name \"{name}\""));
                }
            }
        }
        "identifier" if fc.text(n) == "Any" && ancestors(n).take(4).any(|a| a.kind() == "type") => {
            fc.push(out, n, RuleId::SL021, "Explicit Any type");
        }
        "import_statement" | "import_from_statement" => import_rules(fc, n, ctx, out),
        _ => {}
    });
}

fn exception_type<'t>(fc: &FileCtx<'t>, n: Node<'t>) -> Option<&'t str> {
    let first = named_children(n)
        .into_iter()
        .find(|c| c.kind() != "block")?;
    let ty = if first.kind() == "as_pattern" {
        named_children(first).into_iter().next()?
    } else {
        first
    };
    Some(fc.text(ty))
}

fn is_noop(fc: &FileCtx, s: Node) -> bool {
    match s.kind() {
        "pass_statement" | "continue_statement" => true,
        "expression_statement" => fc.text(s).trim() == "...",
        _ => false,
    }
}

fn is_log_only(fc: &FileCtx, s: Node) -> bool {
    if s.kind() != "expression_statement" {
        return false;
    }
    named_children(s).first().is_some_and(|call| {
        call.kind() == "call"
            && call
                .child_by_field_name("function")
                .is_some_and(|f| LOG_CALL.is_match(fc.text(f)))
    })
}

fn block_statements(n: Node) -> Vec<Node> {
    named_children(n)
        .into_iter()
        .find(|c| c.kind() == "block")
        .map(named_children)
        .unwrap_or_default()
}

fn except_rules(fc: &FileCtx, n: Node, out: &mut Vec<Finding>) {
    let ty = exception_type(fc, n);
    let body = block_statements(n);
    let broad = matches!(ty, None | Some("Exception" | "BaseException"));
    if ty.is_none() {
        fc.push(out, n, RuleId::SL011, "Bare except:");
    }
    let label = ty
        .map(|t| format!("except {t}"))
        .unwrap_or_else(|| "except".into());
    if broad && !body.is_empty() && body.iter().all(|s| is_noop(fc, *s)) {
        fc.push(
            out,
            n,
            RuleId::SL010,
            format!("{label}: pass — the error disappears"),
        );
    } else if broad
        && !body.is_empty()
        && body.iter().all(|s| is_log_only(fc, *s) || is_noop(fc, *s))
    {
        fc.push(
            out,
            n,
            RuleId::SL010,
            format!("{label} only logs and carries on"),
        );
    } else if ty.is_some() && broad {
        fc.push(out, n, RuleId::SL012, format!("Broad {label}"));
    }
}

fn body_without_docstring(body: Node) -> Vec<Node> {
    let mut stmts = named_children(body);
    if let Some(first) = stmts.first() {
        let is_doc = first.kind() == "expression_statement"
            && named_children(*first)
                .first()
                .is_some_and(|c| c.kind() == "string");
        if is_doc {
            stmts.remove(0);
        }
    }
    stmts
}

/// (enclosing class node, decorator names) for a function definition.
fn function_context<'t>(fc: &FileCtx, n: Node<'t>) -> (Option<Node<'t>>, HashSet<String>) {
    let mut decos = HashSet::new();
    let mut holder = n;
    if let Some(p) = n.parent().filter(|p| p.kind() == "decorated_definition") {
        for d in named_children(p)
            .into_iter()
            .filter(|c| c.kind() == "decorator")
        {
            let txt = fc.text(d).trim_start_matches('@');
            let name = txt
                .split('(')
                .next()
                .unwrap_or("")
                .rsplit('.')
                .next()
                .unwrap_or("");
            decos.insert(name.to_string());
        }
        holder = p;
    }
    let class = holder
        .parent()
        .filter(|b| b.kind() == "block")
        .and_then(|b| b.parent())
        .filter(|c| c.kind() == "class_definition");
    (class, decos)
}

fn class_bases(fc: &FileCtx, class: Node) -> Vec<String> {
    class
        .child_by_field_name("superclasses")
        .map(|s| {
            named_children(s)
                .into_iter()
                .filter(|a| matches!(a.kind(), "identifier" | "attribute" | "subscript"))
                .map(|a| {
                    fc.text(a)
                        .split('[')
                        .next()
                        .unwrap_or("")
                        .rsplit('.')
                        .next()
                        .unwrap_or("")
                        .to_string()
                })
                .collect()
        })
        .unwrap_or_default()
}

struct Param {
    name: String,
    annotation: Option<String>,
    default_none: bool,
}

fn params(fc: &FileCtx, n: Node) -> Option<Vec<Param>> {
    let mut out = Vec::new();
    for p in named_children(n.child_by_field_name("parameters")?) {
        let (name, ann, default_none) = match p.kind() {
            "identifier" => (fc.text(p).to_string(), None, false),
            "typed_parameter" => {
                let id = named_children(p)
                    .into_iter()
                    .find(|c| c.kind() == "identifier");
                id?;
                (
                    fc.text(id?).to_string(),
                    p.child_by_field_name("type")
                        .map(|t| fc.text(t).to_string()),
                    false,
                )
            }
            "default_parameter" | "typed_default_parameter" => {
                let name = fc.text(p.child_by_field_name("name")?).to_string();
                let none = p
                    .child_by_field_name("value")
                    .is_some_and(|v| fc.text(v) == "None");
                (
                    name,
                    p.child_by_field_name("type")
                        .map(|t| fc.text(t).to_string()),
                    none,
                )
            }
            "list_splat_pattern" | "dictionary_splat_pattern" => return None,
            _ => continue,
        };
        out.push(Param {
            name,
            annotation: ann,
            default_none,
        });
    }
    Some(out)
}

fn function_rules(fc: &FileCtx, n: Node, out: &mut Vec<Finding>) {
    let Some(name_node) = n.child_by_field_name("name") else {
        return;
    };
    let name = fc.text(name_node);
    let Some(body) = n.child_by_field_name("body") else {
        return;
    };
    let stmts = body_without_docstring(body);
    let (class, decos) = function_context(fc, n);
    let bases: HashSet<String> = class
        .map(|c| class_bases(fc, c))
        .unwrap_or_default()
        .into_iter()
        .collect();
    let abstractish = decos.iter().any(|d| {
        matches!(
            d.as_str(),
            "abstractmethod" | "overload" | "abstractproperty"
        )
    }) || bases.contains("Protocol")
        || bases.contains("ABC");

    // stub
    if !abstractish && stmts.len() == 1 {
        let s = stmts[0];
        let raises_ni = s.kind() == "raise_statement" && fc.text(s).contains("NotImplementedError");
        let is_method = class.is_some();
        let overrides = bases
            .iter()
            .any(|b| !matches!(b.as_str(), "object" | "Exception" | "BaseException"));
        let is_pass = s.kind() == "pass_statement";
        if (raises_ni && !is_method)
            || (is_pass && (!is_method || overrides) && !name.starts_with('_'))
        {
            fc.push(
                out,
                name_node,
                RuleId::SL030,
                format!("\"{name}\" is not implemented"),
            );
        }
    }
    // long
    let len = n.end_position().row - n.start_position().row + 1;
    if len > 60 {
        fc.push(
            out,
            name_node,
            RuleId::SL053,
            format!("\"{name}\" is {len} lines long"),
        );
    }
    if RX_GENERIC_NAME.is_match(name) {
        fc.push(
            out,
            name_node,
            RuleId::SL052,
            format!("Filler name \"{name}\""),
        );
    }
    let Some(ps) = params(fc, n) else { return };
    let plain: Vec<&str> = ps
        .iter()
        .map(|p| p.name.as_str())
        .filter(|p| !matches!(*p, "self" | "cls"))
        .collect();

    // pass-through wrapper
    if !plain.is_empty()
        && stmts.len() == 1
        && stmts[0].kind() == "return_statement"
        && !name.starts_with("__")
    {
        let mut val = named_children(stmts[0]).into_iter().next();
        if let Some(v) = val.filter(|v| v.kind() == "await") {
            val = named_children(v).into_iter().next();
        }
        if let Some(call) = val.filter(|v| v.kind() == "call") {
            let inner = call
                .child_by_field_name("function")
                .map(|f| fc.text(f))
                .unwrap_or("");
            let args = call
                .child_by_field_name("arguments")
                .map(named_children)
                .unwrap_or_default();
            let all_idents = args.iter().all(|a| a.kind() == "identifier");
            let names: Vec<&str> = args.iter().map(|a| fc.text(*a)).collect();
            let sibling = RX_SIBLING.is_match(inner);
            if all_idents && names == plain && sibling && inner.rsplit('.').next() != Some(name) {
                fc.push(
                    out,
                    name_node,
                    RuleId::SL050,
                    format!("\"{name}\" only forwards to \"{inner}\""),
                );
            }
        }
    }

    // defensive overcheck
    let ann: HashMap<&str, &str> = ps
        .iter()
        .filter(|p| !p.default_none)
        .filter_map(|p| {
            p.annotation
                .as_deref()
                .filter(|a| !RX_OPTIONALISH.is_match(a))
                .map(|a| (p.name.as_str(), a))
        })
        .collect();
    if ann.is_empty() {
        return;
    }
    each_node(body, |s| {
        if s.kind() != "if_statement" {
            return;
        }
        let Some(cond) = s.child_by_field_name("condition") else {
            return;
        };
        let ct = fc.text(cond).trim();
        let target = if let Some(m) = RX_NOT_ISINSTANCE.captures(ct) {
            let (var, ty) = (m.get(1).unwrap().as_str(), m.get(2).unwrap().as_str());
            ann.get(var)
                .filter(|a| a.split('[').next() == Some(ty))
                .map(|_| var)
        } else {
            RX_IS_NONE
                .captures(ct)
                .map(|m| m.get(1).unwrap().as_str())
                .filter(|v| ann.contains_key(v))
        };
        if let Some(v) = target {
            fc.push(
                out,
                s,
                RuleId::SL054,
                format!(
                    "\"{v}: {}\" is already typed; the check is redundant",
                    ann[v]
                ),
            );
        }
    });
}

fn class_facts(fc: &FileCtx, n: Node, ctx: &mut Context) {
    let Some(name) = n.child_by_field_name("name") else {
        return;
    };
    let bases = class_bases(fc, n);
    let has_metaclass = n.child_by_field_name("superclasses").is_some_and(|s| {
        named_children(s)
            .iter()
            .any(|a| a.kind() == "keyword_argument" && fc.text(*a).starts_with("metaclass"))
    });
    if bases.iter().any(|b| b == "ABC" || b == "Protocol") || has_metaclass {
        let (l, c) = fc.at(name);
        ctx.add_interface(fc.text(name), fc.path, l, c);
    }
    for b in bases {
        ctx.add_implementation(&b);
    }
}

fn import_guarded(fc: &FileCtx, n: Node) -> bool {
    ancestors(n).any(|a| match a.kind() {
        "if_statement" => a
            .child_by_field_name("condition")
            .is_some_and(|c| fc.text(c).contains("TYPE_CHECKING")),
        "try_statement" => named_children(a).iter().any(|h| {
            h.kind() == "except_clause"
                && exception_type(fc, *h)
                    .is_some_and(|t| t.contains("ImportError") || t.contains("ModuleNotFoundError"))
        }),
        _ => false,
    })
}

fn import_rules(fc: &FileCtx, n: Node, ctx: &mut Context, out: &mut Vec<Finding>) {
    if import_guarded(fc, n) {
        return;
    }
    let modules: Vec<String> = if n.kind() == "import_from_statement" {
        match n.child_by_field_name("module_name") {
            Some(m) if m.kind() == "dotted_name" => vec![fc.text(m).to_string()],
            _ => return, // relative import
        }
    } else {
        named_children(n)
            .into_iter()
            .map(|c| {
                if c.kind() == "aliased_import" {
                    c.child_by_field_name("name").unwrap_or(c)
                } else {
                    c
                }
            })
            .map(|c| fc.text(c).to_string())
            .collect()
    };
    for m in modules {
        let top = m.split('.').next().unwrap_or("");
        if ctx.python_import_missing(fc.path, top) {
            fc.push(
                out,
                n,
                RuleId::SL070,
                format!("\"{top}\" is not declared in requirements/pyproject"),
            );
        }
    }
}
