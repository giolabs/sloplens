# Rule catalogue

Every finding carries a code like `SL010`. This page explains each one: what it catches, an example of the slop and the fixed version, how to fix it, and which existing linter rule prevents it upstream.

- **error**: fails the run and blocks the Claude Code PostToolUse hook. Reserved for findings with no legitimate reading.
- **warning**: adds its weight to the Slop Score; needs judgement.
- **weight**: points per finding. The score is the weighted points per thousand lines mapped onto 0–100 (see the README).

Refer to a rule by code (`SL010`) or name (`swallowed-error`) in `.sloplens.json` and in suppression comments such as `// sloplens-ignore-next-line SL010`. `sloplens --list-rules` prints the catalogue.

## Index

| Code | Name | Severity | Languages |
| --- | --- | --- | --- |
| [SL001](#sl001) | `elision-comment` | error | ts, py, rs |
| [SL002](#sl002) | `chat-residue` | error | ts, py, rs |
| [SL003](#sl003) | `markdown-fence` | error | ts, py, rs |
| [SL004](#sl004) | `placeholder-secret` | error | ts, py, rs |
| [SL010](#sl010) | `swallowed-error` | error | ts, py, rs |
| [SL011](#sl011) | `bare-except` | error | py |
| [SL012](#sl012) | `broad-except` | warning | py |
| [SL020](#sl020) | `type-escape` | error | ts, rs |
| [SL021](#sl021) | `explicit-any` | warning | ts, py |
| [SL022](#sl022) | `blanket-suppression` | warning | ts, py, rs |
| [SL030](#sl030) | `stub-body` | error | ts, py, rs |
| [SL040](#sl040) | `obvious-comment` | warning | ts, py, rs |
| [SL041](#sl041) | `narrative-comment` | warning | ts, py, rs |
| [SL042](#sl042) | `hedging-comment` | warning | ts, py, rs |
| [SL043](#sl043) | `todo-left` | warning | ts, py, rs |
| [SL044](#sl044) | `commented-out-code` | warning | ts, py, rs |
| [SL045](#sl045) | `comment-density` | warning | ts, py, rs |
| [SL050](#sl050) | `pass-through-wrapper` | warning | ts, py, rs |
| [SL051](#sl051) | `single-impl-interface` | warning | ts, py, rs |
| [SL052](#sl052) | `generic-name` | warning | ts, py, rs |
| [SL053](#sl053) | `long-function` | warning | ts, py, rs |
| [SL054](#sl054) | `defensive-overcheck` | warning | py |
| [SL060](#sl060) | `duplicate-block` | warning | ts, py, rs |
| [SL070](#sl070) | `undeclared-import` | error | ts, py, rs |
| [SL080](#sl080) | `debug-leftover` | warning | ts, rs |

## AI artifacts

<a id="sl001"></a>

### SL001 `elision-comment`

**error** · weight 8 · ts, py, rs

Elision comment: the agent truncated code ("... rest of code unchanged").

Slop:

```ts
export class OrderService {
  total(items: Item[]): number {
    return items.reduce((sum, i) => sum + i.price, 0);
  }

  // ... rest of the methods unchanged
}
```

Fixed:

```ts
export class OrderService {
  total(items: Item[]): number {
    return items.reduce((sum, i) => sum + i.price, 0);
  }

  cancel(id: string): Promise<void> {
    return this.repo.updateStatus(id, "cancelled");
  }
}
```

**Fix:** Restore the omitted code from git or ask the agent for the complete file.

<a id="sl002"></a>

### SL002 `chat-residue`

**error** · weight 8 · ts, py, rs

Assistant chat text left in the code ("Here's the updated...", "Certainly!").

Slop:

```python
# Here's the updated service with improved error handling
def total(items: list[Item]) -> int:
    return sum(i.price for i in items)
```

Fixed:

```python
def total(items: list[Item]) -> int:
    return sum(i.price for i in items)
```

**Fix:** Delete the conversational text.

<a id="sl003"></a>

### SL003 `markdown-fence`

**error** · weight 8 · ts, py, rs

Markdown code fence (```) inside a source file.

Slop:

```python
```python
def total(items: list[Item]) -> int:
    return sum(i.price for i in items)
```
```

Fixed:

```python
def total(items: list[Item]) -> int:
    return sum(i.price for i in items)
```

**Fix:** Delete the ``` lines left over from copy/paste.

<a id="sl004"></a>

### SL004 `placeholder-secret`

**error** · weight 6 · ts, py, rs

Placeholder credential or value in a string literal.

Slop:

```ts
const client = new Stripe("your-api-key-here");
```

Fixed:

```ts
const key = process.env.STRIPE_KEY;
if (!key) throw new Error("STRIPE_KEY is not set");
const client = new Stripe(key);
```

**Fix:** Read the value from config or the environment and fail when it is missing.

**Prevent it upstream with:** eslint-plugin-no-secrets · ruff S105/S106

## Error handling

<a id="sl010"></a>

### SL010 `swallowed-error`

**error** · weight 7 · ts, py, rs

Empty catch, a catch that only logs and carries on, or (Rust) `let _ =` on a call, `.ok();`, `Err(_) => {}`: the error disappears.

Slop:

```ts
try {
  await payments.charge(order);
} catch (err) {
  console.log("Error:", err);
}
```

Fixed:

```ts
try {
  await payments.charge(order);
} catch (err) {
  throw new ChargeFailed(order.id, { cause: err });
}
```

**Fix:** Handle the error, rethrow it, or stop catching it.

**Prevent it upstream with:** eslint no-empty · ruff S110, BLE001 · clippy let_underscore_must_use

<a id="sl011"></a>

### SL011 `bare-except`

**error** · weight 6 · py

Bare except: also catches KeyboardInterrupt and SystemExit.

Slop:

```python
try:
    config = load(path)
except:
    config = DEFAULTS
```

Fixed:

```python
try:
    config = load(path)
except FileNotFoundError:
    config = DEFAULTS
```

**Fix:** Catch the specific exception you expect.

**Prevent it upstream with:** ruff E722

<a id="sl012"></a>

### SL012 `broad-except`

**warning** · weight 2 · py

except Exception: broad handlers tend to hide bugs.

Slop:

```python
try:
    rows = parse(raw)
except Exception as e:
    rows = fallback(raw)
```

Fixed:

```python
try:
    rows = parse(raw)
except ValueError:
    rows = fallback(raw)
```

**Fix:** Catch the specific exception, or justify the broad catch in a comment.

**Prevent it upstream with:** ruff BLE001

## Types

<a id="sl020"></a>

### SL020 `type-escape`

**error** · weight 5 · ts, rs

Type-system escape hatch (as any, as unknown as T, @ts-ignore; unsafe without a SAFETY comment).

Slop:

```ts
const user = (await res.json()) as any;
sendWelcome(user.email);
```

Fixed:

```ts
const user = UserSchema.parse(await res.json());
sendWelcome(user.email);
```

**Fix:** Type the value properly or narrow it with a type guard.

**Prevent it upstream with:** @typescript-eslint/no-explicit-any, ban-ts-comment · clippy undocumented_unsafe_blocks

<a id="sl021"></a>

### SL021 `explicit-any`

**warning** · weight 1 · ts, py

Explicit any / Any type.

Slop:

```ts
function render(props: any) {
  return props.title.toUpperCase();
}
```

Fixed:

```ts
function render(props: { title: string }) {
  return props.title.toUpperCase();
}
```

**Fix:** Use the real type, or unknown plus narrowing.

**Prevent it upstream with:** @typescript-eslint/no-explicit-any · ruff ANN401

<a id="sl022"></a>

### SL022 `blanket-suppression`

**warning** · weight 3 · ts, py, rs

Suppression without a specific rule (eslint-disable, # type: ignore, # noqa, crate-wide #![allow(...)]).

Slop:

```ts
/* eslint-disable */
export const legacy = run(input);
```

Fixed:

```ts
// eslint-disable-next-line no-restricted-imports -- legacy module, removed in #482
export const legacy = run(input);
```

**Fix:** Name the rule you suppress and say why.

**Prevent it upstream with:** eslint-comments/no-unlimited-disable · ruff PGH003, PGH004

## Stubs

<a id="sl030"></a>

### SL030 `stub-body`

**error** · weight 6 · ts, py, rs

Unimplemented function (pass, NotImplementedError, throw new Error('Not implemented'), todo!(), unimplemented!()).

Slop:

```rust
pub fn refund(order: &Order) -> Result<(), Error> {
    todo!()
}
```

Fixed:

```rust
pub fn refund(order: &Order) -> Result<(), Error> {
    gateway::refund(order.payment_id, order.total)
}
```

**Fix:** Implement it or delete it; do not ship stubs.

**Prevent it upstream with:** ruff PIE790 (partial) · clippy todo, unimplemented

## Comments

<a id="sl040"></a>

### SL040 `obvious-comment`

**warning** · weight 1 · ts, py, rs

The comment restates the next line of code.

Slop:

```ts
// Get the user by id
const user = await this.userRepo.findById(id);
```

Fixed:

```ts
// Soft-deleted users are kept for 30 days; findById hides them.
const user = await this.userRepo.findById(id);
```

**Fix:** Delete it, or explain why instead of what.

<a id="sl041"></a>

### SL041 `narrative-comment`

**warning** · weight 2 · ts, py, rs

Narrative or diff-anchored comment ("Now we...", "Step 1:", "Added error handling").

Slop:

```python
def report(rows: list[Row]) -> str:
    # Step 1: validate the data
    validate(rows)
    return render(rows)
```

Fixed:

```python
def report(rows: list[Row]) -> str:
    validate(rows)
    return render(rows)
```

**Fix:** Delete it: history belongs in the commit message, not the code.

<a id="sl042"></a>

### SL042 `hedging-comment`

**warning** · weight 3 · ts, py, rs

Comment admitting a shortcut ("for now", "should work", "in a real app...").

Slop:

```ts
// For now, just keep it in memory. In a real app you would persist it.
cache.set(order.id, order);
```

Fixed:

```ts
await this.orders.save(order);
```

**Fix:** Resolve the shortcut or open a ticket and reference it.

**Prevent it upstream with:** eslint no-warning-comments (partial)

<a id="sl043"></a>

### SL043 `todo-left`

**warning** · weight 1 · ts, py, rs

TODO/FIXME/HACK/XXX without a ticket reference.

Slop:

```python
def sync() -> None:
    # TODO handle rate limits
    client.push(batch())
```

Fixed:

```python
def sync() -> None:
    # TODO(OPS-214): back off on 429 responses
    client.push(batch())
```

**Fix:** Resolve it or add a ticket ID.

**Prevent it upstream with:** eslint no-warning-comments · ruff FIX, TD

<a id="sl044"></a>

### SL044 `commented-out-code`

**warning** · weight 2 · ts, py, rs

Block of commented-out code.

Slop:

```ts
export function total(items: Item[]): number {
  // const tax = computeTax(items);
  // return subtotal(items) + tax;
  return subtotal(items);
}
```

Fixed:

```ts
export function total(items: Item[]): number {
  return subtotal(items) + shipping(items);
}
```

**Fix:** Delete it; git keeps the history.

**Prevent it upstream with:** ruff ERA001 · eslint-plugin-etc/no-commented-out-code

<a id="sl045"></a>

### SL045 `comment-density`

**warning** · weight 3 · ts, py, rs

Line-comment density far above normal for the file size.

**Slop:** A file where most lines are line comments narrating what each line does.

**Fixed:** Comments only where a decision needs explaining.

**Fix:** Keep the comments that explain decisions.

## Design

<a id="sl050"></a>

### SL050 `pass-through-wrapper`

**warning** · weight 3 · ts, py, rs

Function that only forwards its arguments to a sibling function.

Slop:

```ts
class OrderService {
  getOrder(id: string) {
    return this.repo.find(id);
  }

  findOrder(id: string) {
    return this.getOrder(id);
  }
}
```

Fixed:

```ts
class OrderService {
  getOrder(id: string) {
    return this.repo.find(id);
  }
}
```

**Fix:** Call the inner function directly.

<a id="sl051"></a>

### SL051 `single-impl-interface`

**warning** · weight 3 · ts, py, rs

I-prefixed interface, abstract class, ABC or trait with a single implementation.

Slop:

```ts
interface IOrderRepository {
  find(id: string): Promise<Order>;
}

class PgOrderRepository implements IOrderRepository {
  async find(id: string): Promise<Order> {
    return db.orders.get(id);
  }
}
```

Fixed:

```ts
class OrderRepository {
  async find(id: string): Promise<Order> {
    return db.orders.get(id);
  }
}
```

**Fix:** Use the concrete class until a second implementation exists.

<a id="sl052"></a>

### SL052 `generic-name`

**warning** · weight 1 · ts, py, rs

Filler name (processData, handleData, result2).

Slop:

```ts
export function processData(data: Order[]) {
  const result2 = data.filter((o) => o.paid);
  return result2;
}
```

Fixed:

```ts
export function paidOrders(orders: Order[]) {
  return orders.filter((o) => o.paid);
}
```

**Fix:** Name it after its domain intent.

**Prevent it upstream with:** eslint id-denylist · pylint disallowed-name

<a id="sl053"></a>

### SL053 `long-function`

**warning** · weight 3 · ts, py, rs

Function longer than 60 lines (the dominant smell in agent-written code).

**Slop:** A single `import_orders` function of 80 lines that parses, validates, dedupes, saves and notifies.

Fixed:

```python
def import_orders(raw: str) -> None:
    orders = dedupe(validate(parse(raw)))
    save(orders)
    notify(orders)
```

**Fix:** Extract named steps.

**Prevent it upstream with:** eslint max-lines-per-function, complexity · ruff C901, PLR0915

<a id="sl054"></a>

### SL054 `defensive-overcheck`

**warning** · weight 2 · py

isinstance/None check on a parameter already typed as non-optional.

Slop:

```python
def total(items: list) -> float:
    if items is None:
        return 0.0
    return sum(i.price for i in items)
```

Fixed:

```python
def total(items: list) -> float:
    return sum(i.price for i in items)
```

**Fix:** Trust the annotation or make it Optional explicitly.

**Prevent it upstream with:** mypy --strict (partial)

## Duplication

<a id="sl060"></a>

### SL060 `duplicate-block`

**warning** · weight 4 · ts, py, rs

Block of 6+ lines duplicated elsewhere in the scanned code.

**Slop:** The same block of six or more lines pasted into two services.

**Fixed:** One shared function, called from both services.

**Fix:** Extract a shared function or reuse the existing one.

**Prevent it upstream with:** jscpd · pylint R0801

## Dependencies

<a id="sl070"></a>

### SL070 `undeclared-import`

**error** · weight 6 · ts, py, rs

Import of a package not declared in package.json, requirements/pyproject or Cargo.toml: possibly hallucinated (slopsquatting).

Slop:

```python
import requests_retry_magic  # not in requirements.txt
```

Fixed:

```python
import requests  # declared in requirements.txt
```

**Fix:** Check that the package exists and is the right one before adding it.

**Prevent it upstream with:** eslint import/no-extraneous-dependencies · deptry · Socket

## Debug leftovers

<a id="sl080"></a>

### SL080 `debug-leftover`

**warning** · weight 1 · ts, rs

Leftover console.log, debugger statement or dbg!().

Slop:

```rust
pub fn total(items: &[Item]) -> u64 {
    let sum = items.iter().map(|i| i.price).sum();
    dbg!(sum);
    sum
}
```

Fixed:

```rust
pub fn total(items: &[Item]) -> u64 {
    items.iter().map(|i| i.price).sum()
}
```

**Fix:** Use the project logger or delete it.

**Prevent it upstream with:** eslint no-console, no-debugger · clippy dbg_macro

---

The runnable examples were checked against sloplens 0.2.0: each "Slop" snippet triggers its rule and each "Fixed" snippet does not. SL045, SL053, SL060 and SL070 need a whole file, several files or a manifest, so their examples are described instead.
