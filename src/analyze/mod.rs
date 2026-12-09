//! Per-file analysis on tree-sitter syntax trees, plus the comment and
//! literal rules both languages share.

pub mod python;
pub mod rust;
pub mod typescript;

use crate::context::Context;
use crate::rules::{Finding, RuleId};
use crate::text::{self, clip};
use std::collections::{BTreeMap, HashSet};
use tree_sitter::{Node, Parser, Tree};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Python,
    TypeScript,
    Tsx,
    Rust,
}

impl Lang {
    pub fn from_path(path: &str) -> Option<Lang> {
        let ext = path.rsplit('.').next()?.to_ascii_lowercase();
        match ext.as_str() {
            "py" => Some(Lang::Python),
            "rs" => Some(Lang::Rust),
            "ts" | "mts" | "cts" => Some(Lang::TypeScript),
            "tsx" | "js" | "jsx" | "mjs" | "cjs" => Some(Lang::Tsx),
            _ => None,
        }
    }

    pub fn short(self) -> &'static str {
        match self {
            Lang::Python => "py",
            Lang::TypeScript | Lang::Tsx => "ts",
            Lang::Rust => "rs",
        }
    }

    pub fn is_typescript_syntax(path: &str) -> bool {
        matches!(path.rsplit('.').next(), Some("ts" | "tsx" | "mts" | "cts"))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommentKind {
    Line,
    Block,
}

#[derive(Debug, Clone)]
pub struct Comment {
    pub line: usize,
    pub col: usize,
    pub text: String,
    pub kind: CommentKind,
}

pub struct Analysis {
    pub path: String,
    pub lang: Lang,
    pub loc: usize,
    pub findings: Vec<Finding>,
    pub lines: Vec<String>,
}

/// Everything a language analyzer needs about one file.
pub struct FileCtx<'a> {
    pub path: &'a str,
    pub src: &'a str,
    pub lines: Vec<&'a str>,
    pub tree: Tree,
    pub comments: Vec<Comment>,
    /// 1-based line numbers holding real code tokens.
    pub code_lines: BTreeMap<usize, &'a str>,
    /// 1-based line numbers strictly inside a multi-line string or comment.
    pub literal_rows: HashSet<usize>,
    pub is_test: bool,
}

impl<'a> FileCtx<'a> {
    pub fn text(&self, n: Node) -> &'a str {
        n.utf8_text(self.src.as_bytes()).unwrap_or("")
    }

    pub fn at(&self, n: Node) -> (usize, usize) {
        let p = n.start_position();
        (p.row + 1, p.column + 1)
    }

    pub fn push(&self, out: &mut Vec<Finding>, n: Node, id: RuleId, msg: impl Into<String>) {
        let (l, c) = self.at(n);
        out.push(Finding::new(self.path, l, c, id, msg));
    }
}

pub fn analyze_file(path: &str, src: &str, ctx: &mut Context) -> Option<Analysis> {
    let lang = Lang::from_path(path)?;
    let mut parser = Parser::new();
    let language: tree_sitter::Language = match lang {
        Lang::Python => tree_sitter_python::LANGUAGE.into(),
        Lang::TypeScript => tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
        Lang::Tsx => tree_sitter_typescript::LANGUAGE_TSX.into(),
        Lang::Rust => tree_sitter_rust::LANGUAGE.into(),
    };
    parser.set_language(&language).ok()?;
    let tree = parser.parse(src, None)?;
    let lines: Vec<&str> = src.split('\n').collect();
    let (comments, code_rows, literal_rows) = scan_tree(&tree, src);
    let code_lines = code_rows
        .into_iter()
        .filter_map(|r| lines.get(r - 1).map(|l| (r, *l)))
        .filter(|(_, l)| !l.trim().is_empty())
        .collect();
    let fc = FileCtx { path, src, lines, tree, comments, code_lines, literal_rows, is_test: crate::is_test_path(path) };

    let mut findings = Vec::new();
    comment_rules(&fc, &mut findings);
    literal_rules(&fc, &mut findings);
    match lang {
        Lang::Python => python::analyze(&fc, ctx, &mut findings),
        Lang::TypeScript | Lang::Tsx => typescript::analyze(&fc, ctx, &mut findings),
        Lang::Rust => {
            rust::analyze(&fc, ctx, &mut findings);
            let ranges = rust::test_ranges(&fc);
            findings.retain(|f| {
                !(crate::TEST_SKIP.contains(&f.rule) && ranges.iter().any(|(a, b)| (*a..=*b).contains(&f.line)))
            });
        }
    }
    ctx.add_blocks(path, &fc.code_lines);

    Some(Analysis {
        path: path.to_string(),
        lang,
        loc: fc.code_lines.len(),
        findings,
        lines: fc.lines.iter().map(|s| s.to_string()).collect(),
    })
}

const COMMENT_KINDS: &[&str] = &["comment", "line_comment", "block_comment"];
const STRING_KINDS: &[&str] = &["string", "template_string", "string_literal", "raw_string_literal"];
const LITERAL_KINDS: &[&str] = &[
    "string",
    "template_string",
    "string_literal",
    "raw_string_literal",
    "comment",
    "line_comment",
    "block_comment",
    "string_content",
    "string_fragment",
];

/// One pass over the tree: comments, rows with code tokens, rows inside literals.
fn scan_tree(tree: &Tree, src: &str) -> (Vec<Comment>, HashSet<usize>, HashSet<usize>) {
    let mut comments = Vec::new();
    let mut code_rows = HashSet::new();
    let mut literal_rows = HashSet::new();
    let mut cursor = tree.walk();
    let mut stack = vec![tree.root_node()];
    while let Some(n) = stack.pop() {
        let kind = n.kind();
        let (sr, er) = (n.start_position().row + 1, n.end_position().row + 1);
        if LITERAL_KINDS.contains(&kind) && er > sr {
            // every row after the first starts inside the literal, including the closing one
            literal_rows.extend(sr + 1..=er);
        }
        if COMMENT_KINDS.contains(&kind) {
            push_comment(n, src, &mut comments);
            continue;
        }
        if n.child_count() == 0 {
            if !matches!(kind, "string_content" | "string_fragment" | "escape_sequence") {
                code_rows.insert(sr);
                code_rows.insert(er);
            }
            continue;
        }
        for c in n.children(&mut cursor).collect::<Vec<_>>().into_iter().rev() {
            stack.push(c);
        }
    }
    comments.sort_by_key(|c| (c.line, c.col));
    (comments, code_rows, literal_rows)
}

fn push_comment(n: Node, src: &str, out: &mut Vec<Comment>) {
    let raw = n.utf8_text(src.as_bytes()).unwrap_or("");
    let p = n.start_position();
    // Rust doc comments document an API, like JSDoc: they get the block-comment rules.
    if let Some(rest) = raw.strip_prefix("///").or_else(|| raw.strip_prefix("//!")) {
        out.push(Comment { line: p.row + 1, col: p.column + 1, text: rest.to_string(), kind: CommentKind::Block });
        return;
    }
    if let Some(rest) = raw.strip_prefix("//").or_else(|| raw.strip_prefix('#')) {
        out.push(Comment { line: p.row + 1, col: p.column + 1, text: rest.to_string(), kind: CommentKind::Line });
        return;
    }
    let body = raw.trim_start_matches("/*").trim_end_matches("*/");
    for (i, part) in body.split('\n').enumerate() {
        let t = part.trim_start();
        let t = t.strip_prefix('*').unwrap_or(t);
        out.push(Comment {
            line: p.row + 1 + i,
            col: if i == 0 { p.column + 1 } else { 1 },
            text: t.trim_start_matches('*').to_string(),
            kind: CommentKind::Block,
        });
    }
}

fn comment_rules(fc: &FileCtx, out: &mut Vec<Finding>) {
    let mut prev: Option<(usize, &str)> = None;
    for c in fc.comments.iter().filter(|c| !c.text.trim().is_empty()) {
        let t = c.text.trim();
        let continuation = prev.is_some_and(|(ln, pt)| c.line == ln + 1 && !pt.ends_with(['.', '!', '?', ':']));
        prev = Some((c.line, t));
        if let Some((id, msg)) = classify_comment(fc, c, t, continuation) {
            out.push(Finding::new(fc.path, c.line, c.col, id, msg));
        }
        // unticketed task markers are reported separately, even inside a narrative comment
        let hedged = c.kind == CommentKind::Line && !continuation && text::RX_HEDGE.is_match(t);
        if !hedged && text::RX_TODO.is_match(t) && !text::RX_TICKET.is_match(t) {
            out.push(Finding::new(fc.path, c.line, c.col, RuleId::SL043, format!("\"{}\"", clip(t, 60))));
        }
    }
    out.extend(commented_out_code(fc));
    out.extend(comment_density(fc));
}

/// The single most specific finding for one comment, if any.
fn classify_comment(fc: &FileCtx, c: &Comment, t: &str, continuation: bool) -> Option<(RuleId, String)> {
    if text::RX_ELISION.is_match(t) {
        return Some((RuleId::SL001, format!("Elision: \"{}\"", clip(t, 60))));
    }
    if text::RX_CHAT.is_match(t) {
        return Some((RuleId::SL002, format!("Chat residue: \"{}\"", clip(t, 60))));
    }
    if c.kind != CommentKind::Line || continuation {
        return None;
    }
    if text::RX_HEDGE.is_match(t) {
        return Some((RuleId::SL042, format!("Admitted shortcut: \"{}\"", clip(t, 60))));
    }
    if text::RX_NARRATIVE.is_match(t) {
        return Some((RuleId::SL041, format!("Narrative comment: \"{}\"", clip(t, 60))));
    }
    if fc.code_lines.contains_key(&c.line) {
        return None;
    }
    let next = (c.line + 1..=c.line + 2).find_map(|k| fc.code_lines.get(&k)).copied().unwrap_or("");
    text::is_obvious_comment(t, next).then(|| (RuleId::SL040, format!("Restates the code: \"{}\"", clip(t, 60))))
}

/// Runs of two or more consecutive line comments that read as code.
fn commented_out_code(fc: &FileCtx) -> Vec<Finding> {
    let codeish: Vec<&Comment> = fc
        .comments
        .iter()
        .filter(|c| c.kind == CommentKind::Line)
        .filter(|c| text::RX_CODEISH.is_match(c.text.trim()) && !text::RX_EXAMPLE.is_match(&c.text))
        .collect();
    let mut out = Vec::new();
    let mut start = 0;
    for i in 1..=codeish.len() {
        let breaks = i == codeish.len() || codeish[i].line != codeish[i - 1].line + 1;
        if breaks {
            if i - start >= 2 {
                let first = codeish[start];
                out.push(Finding::new(
                    fc.path,
                    first.line,
                    first.col,
                    RuleId::SL044,
                    format!("{} lines of commented-out code", i - start),
                ));
            }
            start = i;
        }
    }
    out
}

fn comment_density(fc: &FileCtx) -> Option<Finding> {
    let comment_lines: HashSet<usize> = fc
        .comments
        .iter()
        .filter(|c| c.kind == CommentKind::Line && !c.text.trim().is_empty())
        .map(|c| c.line)
        .collect();
    let n_code = fc.code_lines.len();
    let ratio = comment_lines.len() as f64 / n_code.max(1) as f64;
    (n_code >= 20 && ratio > 0.6).then(|| {
        let msg = format!("{} comment lines for {n_code} lines of code ({:.0}%)", comment_lines.len(), 100.0 * ratio);
        Finding::new(fc.path, 1, 1, RuleId::SL045, msg)
    })
}

/// Markdown fences, chat prose outside comments, placeholder secrets in strings.
fn literal_rules(fc: &FileCtx, out: &mut Vec<Finding>) {
    for (i, raw) in fc.lines.iter().enumerate() {
        let ln = i + 1;
        if fc.literal_rows.contains(&ln) {
            continue;
        }
        let t = raw.trim();
        if t.starts_with("```") {
            out.push(Finding::new(fc.path, ln, 1, RuleId::SL003, "Markdown fence in source code"));
        } else if fc.code_lines.contains_key(&ln)
            && text::RX_CHAT.is_match(t)
            && !t.contains(['"', '`'])
            && !t.contains([';', '{', '}', '(', ')', '='])
        {
            out.push(Finding::new(fc.path, ln, 1, RuleId::SL002, format!("Chat prose in code: \"{}\"", clip(t, 60))));
        }
    }
    let mut stack = vec![fc.tree.root_node()];
    let mut cursor = fc.tree.walk();
    while let Some(n) = stack.pop() {
        if STRING_KINDS.contains(&n.kind()) {
            let s = fc.text(n).trim_matches(|c| matches!(c, '\'' | '"' | '`'));
            if let Some(m) = text::RX_SECRET.find(s) {
                fc.push(out, n, RuleId::SL004, format!("Placeholder: \"{}\"", clip(m.as_str(), 40)));
            }
            continue;
        }
        stack.extend(n.children(&mut cursor).collect::<Vec<_>>());
    }
}

/// Iterate every node in the tree (pre-order).
pub fn each_node<'t>(root: Node<'t>, mut f: impl FnMut(Node<'t>)) {
    let mut cursor = root.walk();
    let mut stack = vec![root];
    while let Some(n) = stack.pop() {
        f(n);
        let kids: Vec<_> = n.children(&mut cursor).collect();
        stack.extend(kids.into_iter().rev());
    }
}

pub fn named_children(n: Node) -> Vec<Node> {
    let mut c = n.walk();
    n.named_children(&mut c).filter(|k| k.kind() != "comment").collect()
}

pub fn ancestors(n: Node) -> impl Iterator<Item = Node> {
    std::iter::successors(n.parent(), |p| p.parent())
}
