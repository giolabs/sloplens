//! Long-form documentation per rule: why it matters, the instruction to add to
//! CLAUDE.md, and a slop/fixed example. Used by `--explain` and the report.
// sloplens-ignore-file: the examples below are intentional slop.

use crate::rules::RuleId;

pub struct RuleDoc {
    pub id: RuleId,
    pub why: &'static str,
    pub claude_rule: &'static str,
    /// Code fence language of the examples.
    pub lang: &'static str,
    /// When false the examples are descriptions, not code.
    pub runnable: bool,
    pub bad: &'static str,
    pub good: &'static str,
}

pub static RULE_DOCS: &[RuleDoc] = &[
    RuleDoc {
        id: RuleId::SL001,
        why: "The agent truncated the file while editing it; the code it called \"unchanged\" is gone.",
        claude_rule: "Always write complete files when editing; never leave `// ... rest of code unchanged` or similar elisions.",
        lang: "ts",
        runnable: true,
        bad: r#"export class OrderService {
  total(items: Item[]): number {
    return items.reduce((sum, i) => sum + i.price, 0);
  }

  // ... rest of the methods unchanged
}"#,
        good: r#"export class OrderService {
  total(items: Item[]): number {
    return items.reduce((sum, i) => sum + i.price, 0);
  }

  cancel(id: string): Promise<void> {
    return this.repo.updateStatus(id, "cancelled");
  }
}"#,
    },
    RuleDoc {
        id: RuleId::SL002,
        why: "Conversation text from the assistant was pasted into the source and ships with it.",
        claude_rule: "Never paste conversational text (\"Here's the updated...\", \"Certainly!\") into source files.",
        lang: "python",
        runnable: true,
        bad: r#"# Here's the updated service with improved error handling
def total(items: list[Item]) -> int:
    return sum(i.price for i in items)"#,
        good: r#"def total(items: list[Item]) -> int:
    return sum(i.price for i in items)"#,
    },
    RuleDoc {
        id: RuleId::SL003,
        why: "Markdown fences left over from copy/paste break the file or hide where the real code starts.",
        claude_rule: "Never leave markdown code fences (```) inside source files.",
        lang: "python",
        runnable: true,
        bad: r#"```python
def total(items: list[Item]) -> int:
    return sum(i.price for i in items)
```"#,
        good: r#"def total(items: list[Item]) -> int:
    return sum(i.price for i in items)"#,
    },
    RuleDoc {
        id: RuleId::SL004,
        why: "A placeholder secret looks configured but fails at runtime, or gets replaced by a real key committed to git.",
        claude_rule: "Never hardcode placeholder credentials; read secrets from configuration or the environment and fail when they are missing.",
        lang: "ts",
        runnable: true,
        bad: r#"const client = new Stripe("your-api-key-here");"#,
        good: r#"const key = process.env.STRIPE_KEY;
if (!key) throw new Error("STRIPE_KEY is not set");
const client = new Stripe(key);"#,
    },
    RuleDoc {
        id: RuleId::SL010,
        why: "The failure is logged or ignored and execution carries on, leaving state inconsistent and the bug invisible.",
        claude_rule: "Never catch an error just to ignore it or log it and continue; rethrow it with context or handle it explicitly.",
        lang: "ts",
        runnable: true,
        bad: r#"try {
  await payments.charge(order);
} catch (err) {
  console.log("Error:", err);
}"#,
        good: r#"try {
  await payments.charge(order);
} catch (err) {
  throw new ChargeFailed(order.id, { cause: err });
}"#,
    },
    RuleDoc {
        id: RuleId::SL011,
        why: "A bare except also catches KeyboardInterrupt and SystemExit, so the program cannot even be stopped cleanly.",
        claude_rule: "Never use a bare `except:`; catch the specific exception you expect.",
        lang: "python",
        runnable: true,
        bad: r#"try:
    config = load(path)
except:
    config = DEFAULTS"#,
        good: r#"try:
    config = load(path)
except FileNotFoundError:
    config = DEFAULTS"#,
    },
    RuleDoc {
        id: RuleId::SL012,
        why: "Catching Exception treats a typo, a bug and an expected failure the same way.",
        claude_rule: "Avoid `except Exception`; catch the specific exceptions you can handle.",
        lang: "python",
        runnable: true,
        bad: r#"try:
    rows = parse(raw)
except Exception as e:
    rows = fallback(raw)"#,
        good: r#"try:
    rows = parse(raw)
except ValueError:
    rows = fallback(raw)"#,
    },
    RuleDoc {
        id: RuleId::SL020,
        why: "The compiler is switched off exactly where a mistake is most likely; type changes go unnoticed until production.",
        claude_rule: "Do not use `as any`, `as unknown as T`, `@ts-ignore` or undocumented `unsafe`; type the value or validate it with a schema.",
        lang: "ts",
        runnable: true,
        bad: r#"const user = (await res.json()) as any;
sendWelcome(user.email);"#,
        good: r#"const user = UserSchema.parse(await res.json());
sendWelcome(user.email);"#,
    },
    RuleDoc {
        id: RuleId::SL021,
        why: "An explicit any opts that value out of type checking for every caller.",
        claude_rule: "Do not use explicit `any`/`Any`; use the real type or `unknown` with narrowing.",
        lang: "ts",
        runnable: true,
        bad: r#"function render(props: any) {
  return props.title.toUpperCase();
}"#,
        good: r#"function render(props: { title: string }) {
  return props.title.toUpperCase();
}"#,
    },
    RuleDoc {
        id: RuleId::SL022,
        why: "A blanket suppression silences every current and future warning in its scope, not just the one that was reviewed.",
        claude_rule: "Never add blanket suppressions (`eslint-disable`, `# type: ignore`, `#![allow(...)]`); name the rule and explain why.",
        lang: "ts",
        runnable: true,
        bad: r#"/* eslint-disable */
export const legacy = run(input);"#,
        good: r#"// eslint-disable-next-line no-restricted-imports -- legacy module, removed in #482
export const legacy = run(input);"#,
    },
    RuleDoc {
        id: RuleId::SL030,
        why: "The function exists and type-checks but does nothing; the gap shows up as a runtime failure.",
        claude_rule: "Never leave stubs (`pass`, `NotImplementedError`, `todo!()`, `throw new Error('Not implemented')`) in production code.",
        lang: "rust",
        runnable: true,
        bad: r#"pub fn refund(order: &Order) -> Result<(), Error> {
    todo!()
}"#,
        good: r#"pub fn refund(order: &Order) -> Result<(), Error> {
    gateway::refund(order.payment_id, order.total)
}"#,
    },
    RuleDoc {
        id: RuleId::SL040,
        why: "A comment that repeats the code adds reading time and goes stale the moment the code changes.",
        claude_rule: "Comment why, not what; do not write comments that restate the next line.",
        lang: "ts",
        runnable: true,
        bad: r#"// Get the user by id
const user = await this.userRepo.findById(id);"#,
        good: r#"// Soft-deleted users are kept for 30 days; findById hides them.
const user = await this.userRepo.findById(id);"#,
    },
    RuleDoc {
        id: RuleId::SL041,
        why: "Narration and change logs belong in the commit message; in the code they describe a history the reader never saw.",
        claude_rule: "Do not write narrative or change-log comments (\"Step 1:\", \"Now we...\", \"Added error handling\").",
        lang: "python",
        runnable: true,
        bad: r#"def report(rows: list[Row]) -> str:
    # Step 1: validate the data
    validate(rows)
    return render(rows)"#,
        good: r#"def report(rows: list[Row]) -> str:
    validate(rows)
    return render(rows)"#,
    },
    RuleDoc {
        id: RuleId::SL042,
        why: "The comment admits a shortcut that was never resolved, so the temporary code becomes permanent.",
        claude_rule: "Do not leave shortcuts behind \"for now\" or \"in a real app\" comments; implement it properly or ask.",
        lang: "ts",
        runnable: true,
        bad: r#"// For now, just keep it in memory. In a real app you would persist it.
cache.set(order.id, order);"#,
        good: r#"await this.orders.save(order);"#,
    },
    RuleDoc {
        id: RuleId::SL043,
        why: "A TODO without a ticket is a task nobody owns.",
        claude_rule: "Every TODO or FIXME must reference a ticket.",
        lang: "python",
        runnable: true,
        bad: r#"def sync() -> None:
    # TODO handle rate limits
    client.push(batch())"#,
        good: r#"def sync() -> None:
    # TODO(OPS-214): back off on 429 responses
    client.push(batch())"#,
    },
    RuleDoc {
        id: RuleId::SL044,
        why: "Commented-out code is dead weight that git already keeps; readers cannot tell whether it still matters.",
        claude_rule: "Never leave commented-out code; delete it.",
        lang: "ts",
        runnable: true,
        bad: r#"export function total(items: Item[]): number {
  // const tax = computeTax(items);
  // return subtotal(items) + tax;
  return subtotal(items);
}"#,
        good: r#"export function total(items: Item[]): number {
  return subtotal(items) + shipping(items);
}"#,
    },
    RuleDoc {
        id: RuleId::SL045,
        why: "When most lines are comments, the few that explain real decisions are lost in narration.",
        claude_rule: "Keep comments for decisions that need explaining; do not narrate the code.",
        lang: "python",
        runnable: false,
        bad: r#"# (a file where most lines are line comments narrating the code)"#,
        good: r#"# (comments only where a decision needs explaining)"#,
    },
    RuleDoc {
        id: RuleId::SL050,
        why: "A function that only forwards its arguments adds a name and a jump without adding behaviour.",
        claude_rule: "Do not create functions that only forward their arguments to another function.",
        lang: "ts",
        runnable: true,
        bad: r#"class OrderService {
  getOrder(id: string) {
    return this.repo.find(id);
  }

  findOrder(id: string) {
    return this.getOrder(id);
  }
}"#,
        good: r#"class OrderService {
  getOrder(id: string) {
    return this.repo.find(id);
  }
}"#,
    },
    RuleDoc {
        id: RuleId::SL051,
        why: "An abstraction with a single implementation adds indirection for a flexibility nobody uses yet.",
        claude_rule: "Do not create interfaces, abstract classes or traits until a second real implementation exists.",
        lang: "ts",
        runnable: true,
        bad: r#"interface IOrderRepository {
  find(id: string): Promise<Order>;
}

class PgOrderRepository implements IOrderRepository {
  async find(id: string): Promise<Order> {
    return db.orders.get(id);
  }
}"#,
        good: r#"class OrderRepository {
  async find(id: string): Promise<Order> {
    return db.orders.get(id);
  }
}"#,
    },
    RuleDoc {
        id: RuleId::SL052,
        why: "Filler names say nothing about what the code does, so every reader has to work it out again.",
        claude_rule: "Name functions and variables after their domain intent, never `processData`, `handleData` or `result2`.",
        lang: "ts",
        runnable: true,
        bad: r#"export function processData(data: Order[]) {
  const result2 = data.filter((o) => o.paid);
  return result2;
}"#,
        good: r#"export function paidOrders(orders: Order[]) {
  return orders.filter((o) => o.paid);
}"#,
    },
    RuleDoc {
        id: RuleId::SL053,
        why: "Long functions are the dominant smell in agent-written code and hide several responsibilities in one place.",
        claude_rule: "Keep functions under 60 lines; extract named steps.",
        lang: "python",
        runnable: false,
        bad: r#"# def import_orders(...):  (80 lines: parse, validate, dedupe, save, notify)"#,
        good: r#"def import_orders(raw: str) -> None:
    orders = dedupe(validate(parse(raw)))
    save(orders)
    notify(orders)"#,
    },
    RuleDoc {
        id: RuleId::SL054,
        why: "Re-checking a typed parameter adds branches that can never run and hides the real contract.",
        claude_rule: "Trust type annotations; do not re-check typed parameters for type or None.",
        lang: "python",
        runnable: true,
        bad: r#"def total(items: list) -> float:
    if items is None:
        return 0.0
    return sum(i.price for i in items)"#,
        good: r#"def total(items: list) -> float:
    return sum(i.price for i in items)"#,
    },
    RuleDoc {
        id: RuleId::SL060,
        why: "Copies drift apart: a fix lands in one and the bug survives in the other.",
        claude_rule: "Before writing a block of code, search for an existing helper; never duplicate blocks.",
        lang: "ts",
        runnable: false,
        bad: r#"// the same 6+ line block pasted in two services"#,
        good: r#"// one shared function, called from both services"#,
    },
    RuleDoc {
        id: RuleId::SL070,
        why: "Models invent package names; an attacker can register one and the install runs their code (slopsquatting).",
        claude_rule: "Never import a package that is not declared in the manifest without checking that it exists and is the right one.",
        lang: "python",
        runnable: false,
        bad: r#"import requests_retry_magic  # not in requirements.txt"#,
        good: r#"import requests  # declared in requirements.txt"#,
    },
    RuleDoc {
        id: RuleId::SL080,
        why: "Debug output leaks into logs and production and buries the messages that matter.",
        claude_rule: "Never leave `console.log`, `debugger` or `dbg!()` in committed code; use the project logger.",
        lang: "rust",
        runnable: true,
        bad: r#"pub fn total(items: &[Item]) -> u64 {
    let sum = items.iter().map(|i| i.price).sum();
    dbg!(sum);
    sum
}"#,
        good: r#"pub fn total(items: &[Item]) -> u64 {
    items.iter().map(|i| i.price).sum()
}"#,
    },
];

pub fn doc(id: RuleId) -> &'static RuleDoc {
    RULE_DOCS.iter().find(|d| d.id == id).expect("every RuleId has documentation")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::RULES;

    #[test]
    fn every_rule_is_documented() {
        for r in RULES {
            assert!(!doc(r.id).why.is_empty() && !doc(r.id).claude_rule.is_empty());
        }
        assert_eq!(RULE_DOCS.len(), RULES.len());
    }
}
