//! Rule catalogue: every rule sloplens can report, with its weight and the
//! existing linter rules that prevent the same problem upstream.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Error,
    Warning,
}

impl Severity {
    pub fn as_str(self) -> &'static str {
        match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Category {
    Artifact,
    ErrorHandling,
    Types,
    Stubs,
    Comments,
    Design,
    Duplication,
    Dependencies,
    Debug,
}

impl Category {
    pub fn label(self) -> &'static str {
        match self {
            Category::Artifact => "AI artifacts",
            Category::ErrorHandling => "Error handling",
            Category::Types => "Types",
            Category::Stubs => "Stubs",
            Category::Comments => "Comments",
            Category::Design => "Design",
            Category::Duplication => "Duplication",
            Category::Dependencies => "Dependencies",
            Category::Debug => "Debug leftovers",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub enum RuleId {
    SL001,
    SL002,
    SL003,
    SL004,
    SL010,
    SL011,
    SL012,
    SL020,
    SL021,
    SL022,
    SL030,
    SL040,
    SL041,
    SL042,
    SL043,
    SL044,
    SL045,
    SL050,
    SL051,
    SL052,
    SL053,
    SL054,
    SL060,
    SL070,
    SL080,
}

pub struct Rule {
    pub id: RuleId,
    pub name: &'static str,
    pub category: Category,
    pub severity: Severity,
    pub weight: u32,
    pub langs: &'static str,
    pub description: &'static str,
    pub fix: &'static str,
    pub linters: &'static str,
}

use Category as C;
use RuleId as R;
use Severity::{Error as E, Warning as W};

pub static RULES: &[Rule] = &[
    Rule {
        id: R::SL001,
        name: "elision-comment",
        category: C::Artifact,
        severity: E,
        weight: 8,
        langs: "ts,py,rs",
        description: "Elision comment: the agent truncated code (\"... rest of code unchanged\").",
        fix: "Restore the omitted code from git or ask the agent for the complete file.",
        linters: "",
    },
    Rule {
        id: R::SL002,
        name: "chat-residue",
        category: C::Artifact,
        severity: E,
        weight: 8,
        langs: "ts,py,rs",
        description: "Assistant chat text left in the code (\"Here's the updated...\", \"Certainly!\").",
        fix: "Delete the conversational text.",
        linters: "",
    },
    Rule {
        id: R::SL003,
        name: "markdown-fence",
        category: C::Artifact,
        severity: E,
        weight: 8,
        langs: "ts,py,rs",
        description: "Markdown code fence (```) inside a source file.",
        fix: "Delete the ``` lines left over from copy/paste.",
        linters: "",
    },
    Rule {
        id: R::SL004,
        name: "placeholder-secret",
        category: C::Artifact,
        severity: E,
        weight: 6,
        langs: "ts,py,rs",
        description: "Placeholder credential or value in a string literal.",
        fix: "Read the value from config or the environment and fail when it is missing.",
        linters: "eslint-plugin-no-secrets · ruff S105/S106",
    },
    Rule {
        id: R::SL010,
        name: "swallowed-error",
        category: C::ErrorHandling,
        severity: E,
        weight: 7,
        langs: "ts,py,rs",
        description: "Empty catch, a catch that only logs and carries on, or (Rust) `let _ =` on a call, `.ok();`, `Err(_) => {}`: the error disappears.",
        fix: "Handle the error, rethrow it, or stop catching it.",
        linters: "eslint no-empty · ruff S110, BLE001 · clippy let_underscore_must_use",
    },
    Rule {
        id: R::SL011,
        name: "bare-except",
        category: C::ErrorHandling,
        severity: E,
        weight: 6,
        langs: "py",
        description: "Bare except: also catches KeyboardInterrupt and SystemExit.",
        fix: "Catch the specific exception you expect.",
        linters: "ruff E722",
    },
    Rule {
        id: R::SL012,
        name: "broad-except",
        category: C::ErrorHandling,
        severity: W,
        weight: 2,
        langs: "py",
        description: "except Exception: broad handlers tend to hide bugs.",
        fix: "Catch the specific exception, or justify the broad catch in a comment.",
        linters: "ruff BLE001",
    },
    Rule {
        id: R::SL020,
        name: "type-escape",
        category: C::Types,
        severity: E,
        weight: 5,
        langs: "ts,rs",
        description: "Type-system escape hatch (as any, as unknown as T, @ts-ignore; unsafe without a SAFETY comment).",
        fix: "Type the value properly or narrow it with a type guard.",
        linters: "@typescript-eslint/no-explicit-any, ban-ts-comment · clippy undocumented_unsafe_blocks",
    },
    Rule {
        id: R::SL021,
        name: "explicit-any",
        category: C::Types,
        severity: W,
        weight: 1,
        langs: "ts,py",
        description: "Explicit any / Any type.",
        fix: "Use the real type, or unknown plus narrowing.",
        linters: "@typescript-eslint/no-explicit-any · ruff ANN401",
    },
    Rule {
        id: R::SL022,
        name: "blanket-suppression",
        category: C::Types,
        severity: W,
        weight: 3,
        langs: "ts,py,rs",
        description: "Suppression without a specific rule (eslint-disable, # type: ignore, # noqa, crate-wide #![allow(...)]).",
        fix: "Name the rule you suppress and say why.",
        linters: "eslint-comments/no-unlimited-disable · ruff PGH003, PGH004",
    },
    Rule {
        id: R::SL030,
        name: "stub-body",
        category: C::Stubs,
        severity: E,
        weight: 6,
        langs: "ts,py,rs",
        description: "Unimplemented function (pass, NotImplementedError, throw new Error('Not implemented'), todo!(), unimplemented!()).",
        fix: "Implement it or delete it; do not ship stubs.",
        linters: "ruff PIE790 (partial) · clippy todo, unimplemented",
    },
    Rule {
        id: R::SL040,
        name: "obvious-comment",
        category: C::Comments,
        severity: W,
        weight: 1,
        langs: "ts,py,rs",
        description: "The comment restates the next line of code.",
        fix: "Delete it, or explain why instead of what.",
        linters: "",
    },
    Rule {
        id: R::SL041,
        name: "narrative-comment",
        category: C::Comments,
        severity: W,
        weight: 2,
        langs: "ts,py,rs",
        description: "Narrative or diff-anchored comment (\"Now we...\", \"Step 1:\", \"Added error handling\").",
        fix: "Delete it: history belongs in the commit message, not the code.",
        linters: "",
    },
    Rule {
        id: R::SL042,
        name: "hedging-comment",
        category: C::Comments,
        severity: W,
        weight: 3,
        langs: "ts,py,rs",
        description: "Comment admitting a shortcut (\"for now\", \"should work\", \"in a real app...\").",
        fix: "Resolve the shortcut or open a ticket and reference it.",
        linters: "eslint no-warning-comments (partial)",
    },
    Rule {
        id: R::SL043,
        name: "todo-left",
        category: C::Comments,
        severity: W,
        weight: 1,
        langs: "ts,py,rs",
        description: "TODO/FIXME/HACK/XXX without a ticket reference.",
        fix: "Resolve it or add a ticket ID.",
        linters: "eslint no-warning-comments · ruff FIX, TD",
    },
    Rule {
        id: R::SL044,
        name: "commented-out-code",
        category: C::Comments,
        severity: W,
        weight: 2,
        langs: "ts,py,rs",
        description: "Block of commented-out code.",
        fix: "Delete it; git keeps the history.",
        linters: "ruff ERA001 · eslint-plugin-etc/no-commented-out-code",
    },
    Rule {
        id: R::SL045,
        name: "comment-density",
        category: C::Comments,
        severity: W,
        weight: 3,
        langs: "ts,py,rs",
        description: "Line-comment density far above normal for the file size.",
        fix: "Keep the comments that explain decisions.",
        linters: "",
    },
    Rule {
        id: R::SL050,
        name: "pass-through-wrapper",
        category: C::Design,
        severity: W,
        weight: 3,
        langs: "ts,py,rs",
        description: "Function that only forwards its arguments to a sibling function.",
        fix: "Call the inner function directly.",
        linters: "",
    },
    Rule {
        id: R::SL051,
        name: "single-impl-interface",
        category: C::Design,
        severity: W,
        weight: 3,
        langs: "ts,py,rs",
        description: "I-prefixed interface, abstract class, ABC or trait with a single implementation.",
        fix: "Use the concrete class until a second implementation exists.",
        linters: "",
    },
    Rule {
        id: R::SL052,
        name: "generic-name",
        category: C::Design,
        severity: W,
        weight: 1,
        langs: "ts,py,rs",
        description: "Filler name (processData, handleData, result2).",
        fix: "Name it after its domain intent.",
        linters: "eslint id-denylist · pylint disallowed-name",
    },
    Rule {
        id: R::SL053,
        name: "long-function",
        category: C::Design,
        severity: W,
        weight: 3,
        langs: "ts,py,rs",
        description: "Function longer than 60 lines (the dominant smell in agent-written code).",
        fix: "Extract named steps.",
        linters: "eslint max-lines-per-function, complexity · ruff C901, PLR0915",
    },
    Rule {
        id: R::SL054,
        name: "defensive-overcheck",
        category: C::Design,
        severity: W,
        weight: 2,
        langs: "py",
        description: "isinstance/None check on a parameter already typed as non-optional.",
        fix: "Trust the annotation or make it Optional explicitly.",
        linters: "mypy --strict (partial)",
    },
    Rule {
        id: R::SL060,
        name: "duplicate-block",
        category: C::Duplication,
        severity: W,
        weight: 4,
        langs: "ts,py,rs",
        description: "Block of 6+ lines duplicated elsewhere in the scanned code.",
        fix: "Extract a shared function or reuse the existing one.",
        linters: "jscpd · pylint R0801",
    },
    Rule {
        id: R::SL070,
        name: "undeclared-import",
        category: C::Dependencies,
        severity: E,
        weight: 6,
        langs: "ts,py,rs",
        description: "Import of a package not declared in package.json, requirements/pyproject or Cargo.toml: possibly hallucinated (slopsquatting).",
        fix: "Check that the package exists and is the right one before adding it.",
        linters: "eslint import/no-extraneous-dependencies · deptry · Socket",
    },
    Rule {
        id: R::SL080,
        name: "debug-leftover",
        category: C::Debug,
        severity: W,
        weight: 1,
        langs: "ts,rs",
        description: "Leftover console.log, debugger statement or dbg!().",
        fix: "Use the project logger or delete it.",
        linters: "eslint no-console, no-debugger · clippy dbg_macro",
    },
];

pub fn rule(id: RuleId) -> &'static Rule {
    RULES.iter().find(|r| r.id == id).expect("every RuleId has a catalogue entry")
}

pub fn parse_rule(text: &str) -> Option<RuleId> {
    RULES
        .iter()
        .find(|r| format!("{:?}", r.id).eq_ignore_ascii_case(text) || r.name.eq_ignore_ascii_case(text))
        .map(|r| r.id)
}

#[derive(Debug, Clone, Serialize)]
pub struct Finding {
    pub file: String,
    pub line: usize,
    pub col: usize,
    pub rule: RuleId,
    pub message: String,
    pub severity: Severity,
    pub weight: u32,
    pub category: Category,
}

impl Finding {
    pub fn new(file: &str, line: usize, col: usize, id: RuleId, message: impl Into<String>) -> Self {
        let r = rule(id);
        Finding {
            file: file.to_string(),
            line,
            col,
            rule: id,
            message: message.into(),
            severity: r.severity,
            weight: r.weight,
            category: r.category,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_rule_id_is_catalogued_once() {
        let mut ids: Vec<_> = RULES.iter().map(|r| r.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), RULES.len());
    }

    #[test]
    fn parses_rule_by_id_or_name() {
        assert_eq!(parse_rule("sl010"), Some(RuleId::SL010));
        assert_eq!(parse_rule("swallowed-error"), Some(RuleId::SL010));
        assert_eq!(parse_rule("nope"), None);
    }
}
