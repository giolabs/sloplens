# Rule catalogue

Errors block the PostToolUse hook and fail CI by default; warnings add to the score. Refer to a rule by ID (`SL010`) or name (`swallowed-error`) in `.sloplens.json` and in suppression comments.

Regenerate this file with `sloplens --list-rules --format json`.

## AI artifacts

### SL001 `elision-comment`

**error** · weight 8 · ts, py

Elision comment: the agent truncated code ("... rest of code unchanged").

**Fix:** Restore the omitted code from git or ask the agent for the complete file.

### SL002 `chat-residue`

**error** · weight 8 · ts, py

Assistant chat text left in the code ("Here's the updated...", "Certainly!").

**Fix:** Delete the conversational text.

### SL003 `markdown-fence`

**error** · weight 8 · ts, py

Markdown code fence (```) inside a source file.

**Fix:** Delete the ``` lines left over from copy/paste.

### SL004 `placeholder-secret`

**error** · weight 6 · ts, py

Placeholder credential or value in a string literal.

**Fix:** Read the value from config or the environment and fail when it is missing.

**Prevent it upstream with:** eslint-plugin-no-secrets · ruff S105/S106

## Error handling

### SL010 `swallowed-error`

**error** · weight 7 · ts, py

Empty catch, or a catch that only logs and carries on: the error disappears.

**Fix:** Handle the error, rethrow it, or stop catching it.

**Prevent it upstream with:** eslint no-empty · ruff S110, BLE001, SIM105

### SL011 `bare-except`

**error** · weight 6 · py

Bare except: also catches KeyboardInterrupt and SystemExit.

**Fix:** Catch the specific exception you expect.

**Prevent it upstream with:** ruff E722

### SL012 `broad-except`

**warning** · weight 2 · py

except Exception: broad handlers tend to hide bugs.

**Fix:** Catch the specific exception, or justify the broad catch in a comment.

**Prevent it upstream with:** ruff BLE001

## Types

### SL020 `type-escape`

**error** · weight 5 · ts

Type-system escape hatch (as any, as unknown as T, @ts-ignore).

**Fix:** Type the value properly or narrow it with a type guard.

**Prevent it upstream with:** @typescript-eslint/no-explicit-any, ban-ts-comment, no-unsafe-*

### SL021 `explicit-any`

**warning** · weight 1 · ts, py

Explicit any / Any type.

**Fix:** Use the real type, or unknown plus narrowing.

**Prevent it upstream with:** @typescript-eslint/no-explicit-any · ruff ANN401

### SL022 `blanket-suppression`

**warning** · weight 3 · ts, py

Suppression without a specific rule (eslint-disable, # type: ignore, # noqa).

**Fix:** Name the rule you suppress and say why.

**Prevent it upstream with:** eslint-comments/no-unlimited-disable · ruff PGH003, PGH004

## Stubs

### SL030 `stub-body`

**error** · weight 6 · ts, py

Unimplemented function (pass, NotImplementedError, throw new Error('Not implemented')).

**Fix:** Implement it or delete it; do not ship stubs.

**Prevent it upstream with:** ruff PIE790 (partial)

## Comments

### SL040 `obvious-comment`

**warning** · weight 1 · ts, py

The comment restates the next line of code.

**Fix:** Delete it, or explain why instead of what.

### SL041 `narrative-comment`

**warning** · weight 2 · ts, py

Narrative or diff-anchored comment ("Now we...", "Step 1:", "Added error handling").

**Fix:** Delete it: history belongs in the commit message, not the code.

### SL042 `hedging-comment`

**warning** · weight 3 · ts, py

Comment admitting a shortcut ("for now", "should work", "in a real app...").

**Fix:** Resolve the shortcut or open a ticket and reference it.

**Prevent it upstream with:** eslint no-warning-comments (partial)

### SL043 `todo-left`

**warning** · weight 1 · ts, py

TODO/FIXME/HACK/XXX without a ticket reference.

**Fix:** Resolve it or add a ticket ID.

**Prevent it upstream with:** eslint no-warning-comments · ruff FIX, TD

### SL044 `commented-out-code`

**warning** · weight 2 · ts, py

Block of commented-out code.

**Fix:** Delete it; git keeps the history.

**Prevent it upstream with:** ruff ERA001 · eslint-plugin-etc/no-commented-out-code

### SL045 `comment-density`

**warning** · weight 3 · ts, py

Line-comment density far above normal for the file size.

**Fix:** Keep the comments that explain decisions.

## Design

### SL050 `pass-through-wrapper`

**warning** · weight 3 · ts, py

Function that only forwards its arguments to a sibling function.

**Fix:** Call the inner function directly.

### SL051 `single-impl-interface`

**warning** · weight 3 · ts, py

I-prefixed interface, abstract class or ABC with a single implementation.

**Fix:** Use the concrete class until a second implementation exists.

### SL052 `generic-name`

**warning** · weight 1 · ts, py

Filler name (processData, handleData, result2).

**Fix:** Name it after its domain intent.

**Prevent it upstream with:** eslint id-denylist · pylint disallowed-name

### SL053 `long-function`

**warning** · weight 3 · ts, py

Function longer than 60 lines (the dominant smell in agent-written code).

**Fix:** Extract named steps.

**Prevent it upstream with:** eslint max-lines-per-function, complexity · ruff C901, PLR0915

### SL054 `defensive-overcheck`

**warning** · weight 2 · py

isinstance/None check on a parameter already typed as non-optional.

**Fix:** Trust the annotation or make it Optional explicitly.

**Prevent it upstream with:** mypy --strict (partial)

## Duplication

### SL060 `duplicate-block`

**warning** · weight 4 · ts, py

Block of 6+ lines duplicated elsewhere in the scanned code.

**Fix:** Extract a shared function or reuse the existing one.

**Prevent it upstream with:** jscpd · pylint R0801

## Dependencies

### SL070 `undeclared-import`

**error** · weight 6 · ts, py

Import of a package not declared in the manifest: possibly hallucinated (slopsquatting).

**Fix:** Check that the package exists and is the right one before adding it.

**Prevent it upstream with:** eslint import/no-extraneous-dependencies · deptry · Socket

## Debug leftovers

### SL080 `debug-leftover`

**warning** · weight 1 · ts

Leftover console.log or debugger statement.

**Fix:** Use the project logger or delete it.

**Prevent it upstream with:** eslint no-console, no-debugger · ruff T201
