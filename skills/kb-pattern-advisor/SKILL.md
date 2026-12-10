---
name: kb-pattern-advisor
description: Advises on design patterns using my criteria and the GoF catalog in my knowledge base, in two modes. Advise mode decides whether a pattern is worth using for a described design problem. Review mode reads existing code or a diff and finds places where a pattern is missing or where one is overengineered. Use when code has growing conditionals, multiple variants of a behavior, creation or integration complexity, when asked which pattern to apply, or when asked to review code for design patterns. Plain code is a valid answer.
---

# KB Pattern Advisor

A pattern is a tool, not a goal. "No pattern" is a valid and often correct answer.

## Knowledge base

The KB documents live in `{{KB_REFERENCES}}/`. Read them from there, not from memory.

## Choose the mode

- **Advise:** the user describes a design problem or asks which pattern fits. Go to "Advise mode".
- **Review:** the user points at code (files, a diff, a module) or asks for a design review. Go to "Review mode".

Both modes start the same way. Read `{{KB_REFERENCES}}/preferences/design-patterns.md` (my criteria, with a worked example for and against Strategy), then `{{KB_REFERENCES}}/design-patterns/DESIGN-PATTERNS-GUIDELINES.md`. If they disagree with the catalog, my preference wins.

## Advise mode

1. **State the problem**, not the solution: what varies, what must stay stable, how likely it is to change, and what it costs today.
2. **Apply the threshold from my criteria.** A couple of simple `if/else` branches stay as they are. Consider a pattern when there are several variants with different behavior or configuration, or a new variant is likely and should not touch working code.
3. **Check simpler options first,** in this order: a plain function or parameter, a lookup map (`{{KB_REFERENCES}}/preferences/conditionals.md`), an injected function, then a pattern.
4. **Open only the pattern file you are considering** (`{{KB_REFERENCES}}/design-patterns/<category>/<name>.md`) and read its "When NOT to Use" before recommending it.
5. **Check the project:** existing architecture, language features and framework conventions. Match them. Read the guide for the language in `{{KB_REFERENCES}}/technology-guides/languages/` when one exists: some patterns reduce to a function, a map or a trait in a given language, and its "Idioms and KB rules" table says where the language idiom wins.

Output (one short line per field, no intro/outro prose; follow `{{KB_REFERENCES}}/preferences/communication.md`):

```
Problem: <one line>
Recommendation: <pattern name | no pattern>
Why: <concrete benefit, tied to this code>
Cost: <added files, indirection>
Alternatives considered: <simpler option and why it is or is not enough>
Where it lives: <path, per {{KB_REFERENCES}}/architecture/scope-based-organization.md>
```

## Review mode

1. **Scope.** Review the diff or the files named. Without a scope, review the code changed in the current task. Do not sweep the whole repository unless asked.
2. **Look in both directions.**

   Missing pattern (`opportunity`):
   - A chain of `if`/`switch` on a type, channel, provider or status that keeps growing, with different behavior per branch (Strategy, or a lookup map first).
   - The same variant logic repeated in several places, so adding a variant means editing many files.
   - A constructor or function with many optional parameters that is hard to call correctly (Builder).
   - Code that instantiates concrete classes directly where variants exist (Factory Method, or an injected factory function).
   - An external API or legacy component used directly across the code, with its types leaking in (Adapter, Facade).
   - Global mutable state accessed from many places (replace with dependency injection, not a Singleton).

   Overengineered (`overengineered`):
   - A strategy, factory or interface with a single implementation and no planned second.
   - A wrapper that only forwards calls and resolves no real mismatch.
   - A pattern named in the class (`StrategyImpl`, `FooFactory`) where a function or a map would do.
   - Indirection a reader must follow through several files to reach one simple branch.

3. **Apply the threshold** from my criteria before reporting. A couple of simple branches is `fine`. Say nothing about it.
4. **Check simpler options first** (plain function, parameter, lookup map, injected function) and recommend the simplest that works.
5. **Match the project.** Existing architecture, language features and framework conventions come first.

Output, grouped by verdict, with evidence (one short line per field, no intro/outro prose):

```
[opportunity] <path>:12
Smell: three branches on `channel`, each calling a different API
Suggestion: lookup map of transports ({{KB_REFERENCES}}/preferences/conditionals.md). Strategy only if a fourth channel is likely
Cost: one interface and one file per channel
```

```
[overengineered] <path>:1
Smell: TaxStrategy interface with one implementation
Suggestion: replace with a plain function
```

End with one line stating reviewed vs skipped scope.

## Rules

- Do not introduce a pattern only because it exists in the catalog.
- Review mode reports findings only. Do not refactor working code to match a pattern. Ask first (`{{KB_REFERENCES}}/preferences/refactor.md`).
- Do not report a finding without a concrete place in the code (`file:line`) and the specific smell.
- Do not create an abstraction for a single implementation.
- Keep the pattern's code small and named after the domain (`MessagingTransport`), not after the pattern (`StrategyImpl`).
