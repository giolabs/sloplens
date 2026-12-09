//! Text heuristics shared by both languages: comment classifiers, the
//! obvious-comment detector and the filler-name pattern.

use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

pub static RX_ELISION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?i)(\.\.\.|…)\s*((the )?rest|remaining|existing|other|previous|same|more|additional)\b|",
        r"\b(rest of (the )?(code|file|implementation|class|function|component|methods?)( (is|remains|stays))?( unchanged| the same| here| as before)|",
        r"(existing|previous|original) (code|implementation|logic|methods?) (here|goes here|unchanged|remains|stays)|",
        r"(code|implementation|logic) (remains|stays) (the same|unchanged))\b|^\s*(\.\.\.|…)\s*$"
    ))
    .unwrap()
});

pub static RX_CHAT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?i)^(certainly|sure|of course|absolutely|great question)\b[!,.]|",
        r"\bhere('s| is| are) (the|an?|your) (updated|complete|full|modified|revised|corrected|fixed|refactored|final|new)\b|",
        r"\bas an ai\b|\bi('ve| have) (updated|added|modified|fixed|refactored|implemented|created)\b|",
        r"\bhope (this|that) helps\b|\blet me know if\b|\bi apologi[sz]e\b"
    ))
    .unwrap()
});

pub static RX_NARRATIVE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?i)^(now|next|first|then|finally|lastly),?\s+(we|let'?s|i)\b|^step\s*\d+\b|",
        r"^(here|this is where) we\b|^let('s| us)\b|^we (now|then|will now)\b|",
        r"\bas (requested|you asked|mentioned (above|earlier))\b|",
        r"^(added|changed|updated|fixed|modified|refactored|replaced|improved|enhanced)\s+(the\s+|a\s+|an\s+)?(\w+\s+){0,2}",
        r"(error handling|validation|logging|support|checks?|types?|typing|fallback|try/catch|handling|logic|implementation)\b|^new:|",
        r"\b(new|updated|modified) (code|implementation|version|logic)\b|",
        r"\bthis (function|method|class) (will )?(is used to|handles|takes care)\b"
    ))
    .unwrap()
});

pub static RX_HEDGE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?i)\b(for now|temporar(y|ily)|quick (fix|hack|and dirty)|should work|hopefully|",
        r"in a real (app|application|implementation|world|scenario|project)|",
        r"in production,? (you|we) (would|should|might)|simplified (version|implementation|logic)|",
        r"dummy (data|implementation|value)|mock implementation|for demonstration( purposes)?|",
        r"for simplicity|you (may|might) want to|basic implementation)\b"
    ))
    .unwrap()
});

pub static RX_TODO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(TODO|FIXME|HACK|XXX)\b").unwrap());
pub static RX_TICKET: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(TODO|FIXME|HACK|XXX)\s*[:(\[]?\s*([A-Z]{2,}-\d+|#\d+|\(#?\d+\))").unwrap()
});

pub static RX_SECRET: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?i)(your[-_ ]?(api[-_ ]?)?(key|token|secret|password)[-_ ]?here|\bYOUR_[A-Z_]*(KEY|TOKEN|SECRET|PASSWORD)\b|",
        r"\bsk-[x.*]{6,}|^x{6,}$|<your[-_ ][a-z_ -]+>|\bchangeme\b|\breplace[-_]?me\b|\bpassword123\b)"
    ))
    .unwrap()
});

pub static RX_CODEISH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"^\s*(const |let |var |return\b|if\s*\(|for\s*\(|while\s*\(|import |export |def |class |print\(|",
        r"await |self\.|this\.|[A-Za-z_][\w.]*\s*=\s*\S|[A-Za-z_][\w.]*\(.*\)\s*;?$|\}\s*$|\{\s*$)"
    ))
    .unwrap()
});

pub static RX_EXAMPLE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\b(e\.g\.|i\.e\.|example)\b").unwrap());

pub static RX_GENERIC_NAME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?i)^(process|handle|do|manage|perform|execute)_?(data|stuff|things?|items?|info|it|task)s?$|",
        r"^(data|result|temp|tmp|obj|item|value|info|res|ret)_?\d+$|^(my|the)_?(function|func|var|data|list|object|class)$|",
        r"^helper\d*$|^(foo|bar|baz|qux)$|^do_?something$"
    ))
    .unwrap()
});

static WHY_WORDS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?i)\b(because|since|why|note|hack|workaround|must|otherwise|avoid|careful|warning|important|perf|",
        r"performance|security|bug|issue|ticket|see|https?|eslint|noqa|type:|pragma|license|copyright)\b|@\w+"
    ))
    .unwrap()
});

static RX_WORD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[A-Za-z][A-Za-z0-9]*").unwrap());
static RX_IDENT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[A-Za-z_][A-Za-z0-9_]*").unwrap());
static RX_CAMEL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"([a-z0-9])([A-Z])").unwrap());
static RX_PLUS_ONE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\+=\s*1\b").unwrap());
static RX_RETURN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\breturn\b").unwrap());

const STOP: &[&str] = &[
    "the", "a", "an", "to", "of", "and", "or", "for", "this", "that", "with", "from", "into", "in",
    "on", "at", "by", "is", "are", "be", "it", "its", "we", "our", "as", "if", "then", "new",
    "all", "each", "using", "use", "via", "out", "up",
];

static SYNONYMS: LazyLock<HashMap<&'static str, &'static str>> = LazyLock::new(|| {
    let groups: &[&[&str]] = &[
        &[
            "get", "find", "fetch", "load", "read", "retrieve", "obtain", "query", "select",
            "lookup",
        ],
        &[
            "set", "assign", "update", "store", "save", "write", "put", "persist",
        ],
        &[
            "create",
            "make",
            "build",
            "new",
            "instantiate",
            "construct",
            "init",
            "initialize",
            "add",
            "insert",
            "push",
        ],
        &[
            "delete", "remove", "drop", "destroy", "clear", "erase", "del",
        ],
        &[
            "check", "validate", "verify", "ensure", "if", "is", "has", "assert",
        ],
        &[
            "loop", "iterate", "for", "foreach", "map", "each", "while", "through", "over",
        ],
        &["return", "returns", "give", "yield"],
        &["increment", "increase", "inc", "plus", "bump"],
        &["call", "invoke", "run", "execute", "trigger"],
        &["import", "imports", "require"],
        &["log", "print", "console", "logger", "output"],
        &[
            "parse",
            "convert",
            "transform",
            "format",
            "serialize",
            "stringify",
            "json",
        ],
        &["user", "users"],
        &["item", "items"],
        &["value", "values"],
        &["count", "counter", "total"],
    ];
    let mut m = HashMap::new();
    for g in groups {
        for w in *g {
            m.entry(*w).or_insert(g[0]);
        }
    }
    m
});

pub fn norm_word(w: &str) -> String {
    let mut w = w.to_lowercase();
    for suf in ["ing", "ed", "es", "s"] {
        if w.len() > 4 && w.ends_with(suf) {
            w.truncate(w.len() - suf.len());
            break;
        }
    }
    SYNONYMS.get(w.as_str()).map(|s| s.to_string()).unwrap_or(w)
}

fn ident_words(code: &str) -> HashSet<String> {
    let mut words = HashSet::new();
    for tok in RX_IDENT.find_iter(code) {
        let spaced = RX_CAMEL
            .replace_all(tok.as_str(), "$1 $2")
            .replace('_', " ");
        for p in spaced.split_whitespace() {
            words.insert(norm_word(p));
        }
    }
    if code.contains("++") || RX_PLUS_ONE.is_match(code) {
        words.insert("increment".into());
    }
    if RX_RETURN.is_match(code) {
        words.insert("return".into());
    }
    words
}

/// True when at least 75% of the comment's content words appear in the next line of code.
pub fn is_obvious_comment(comment: &str, next_code: &str) -> bool {
    if next_code.trim().is_empty() || WHY_WORDS.is_match(comment) {
        return false;
    }
    let words: Vec<&str> = RX_WORD.find_iter(comment).map(|m| m.as_str()).collect();
    if words.is_empty() || words.len() > 8 {
        return false;
    }
    let content: Vec<String> = words
        .iter()
        .filter(|w| w.len() >= 2 && !STOP.contains(&w.to_lowercase().as_str()))
        .map(|w| norm_word(w))
        .collect();
    if content.len() < 2 {
        return false;
    }
    let code_words = ident_words(next_code);
    let hits = content.iter().filter(|w| code_words.contains(*w)).count();
    hits as f64 / content.len() as f64 >= 0.75
}

pub fn clip(s: &str, n: usize) -> String {
    let t = s.trim();
    if t.chars().count() <= n {
        t.to_string()
    } else {
        format!("{}…", t.chars().take(n).collect::<String>())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn obvious_comment_detection() {
        assert!(is_obvious_comment(
            "Get the user by id",
            "const user = await this.userRepo.findById(id);"
        ));
        assert!(is_obvious_comment("Increment the counter", "counter++;"));
        assert!(!is_obvious_comment(
            "Prices are in cents to avoid float rounding",
            "return a + b;"
        ));
        assert!(!is_obvious_comment("Scanner", "export * from './scanner';"));
    }

    #[test]
    fn classifiers() {
        assert!(RX_ELISION.is_match("... rest of the methods unchanged"));
        assert!(!RX_ELISION.is_match("Use existing method to avoid undefined reference error"));
        assert!(RX_CHAT.is_match("Here's the updated OrderService"));
        assert!(RX_NARRATIVE.is_match("Step 1: validate the data"));
        assert!(RX_NARRATIVE.is_match("Added error handling"));
        assert!(!RX_NARRATIVE.is_match("Lets a load that outlived the rejection finish"));
        assert!(RX_HEDGE.is_match("For now, just return the data"));
        assert!(RX_GENERIC_NAME.is_match("processData"));
        assert!(!RX_GENERIC_NAME.is_match("handle_request"));
        assert!(RX_SECRET.is_match("your-api-key-here"));
        assert!(RX_TICKET.is_match("TODO(ABC-123): x"));
    }
}
