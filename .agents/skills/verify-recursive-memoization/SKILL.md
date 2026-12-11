---
name: verify-recursive-memoization
description: Verify changes to Parser::parse, Context memoization, dependency scheduling, eviction, and recursive combinators with Quint, TLC, and Rust model-based tests.
---

# Verify recursive memoization

Run this skill after changes to `src/lib.rs`, `src/context.rs`, or recursive combinators in `src/combinators.rs`.
Read [the scope and source mapping](../../../verification/quint/README.md) first.

## Synchronization record

The original base revision is `cc4c44d2f725181f6994c047678aed6a3db7275b`.
The synchronized algorithm revision is `01e3dda7e68549e5713830b43db78e9a414dbb88`.
The verification integration adds only a test module and an observation getter to the covered source.
Read `verification/quint/sync.json` for the actual source hashes and historical precommit patch identity.
Each run records its actual HEAD revision, any uncommitted product patch, and source hashes.
Do not claim a future commit hash.
Do not advance the synchronization revision until you read the covered changes and rerun the comparisons and mutations.

The model owns cache markers, results, call paths, recursion-stack entries, ordered dependency schedules, and evaluator continuations.
The six fixed grammars cover direct recursion, indirect recursion, distinct-value ties, failed seeds, nullable bases, and failed extensions.
The Rust driver calls the real `Parser::parse` implementation and compares results and internal state at completed requests.
Three public API regressions cover failure on `bab`, shorter success on `baba`, and failed extension on `ba`.

## Command

From the repository root, run:

```sh
./scripts/verify-quint
```

If the command reports missing tools, run `./scripts/bootstrap-quint`.
It installs checksum-pinned local tools for Linux x86_64.
It does not install global dependencies.
Do not replace missing tools with skipped tests.

The command requires successful model and public API regressions.
On `bab`, A returns `(3, 21)` and retained B returns `(2, 11)`.
On `baba`, B returns `(4, 22)` and retained A returns `(3, 21)`.
The independent enumeration requires zero mismatches across its unchanged domain.
Historical failing results remain in `verification/quint/evidence.md`.
Do not change expected results to conceal a product regression.

Read `verification/quint/runs/<timestamp>/metadata.json` and its adjacent logs after every run.
Use `/statechart` to interpret each TLA+ result and its shortest counterexample.
Use `/maintain-formal-verification-skill` after source changes that did not rerun this verification.

## Checked scope

The exhaustive TLC instance covers six fixed grammars, alphabet `{a,b,é}`, input lengths zero and one, and every legal ordered request pair.
The model checks strict growth, dependent invalidation, call-path restoration, valid positions, independent fixture semantics, and representation bounds.
The larger Rust/model comparison uses seeds 42 and 43, 64 sampled traces, and 12 fixed traces.
Each trace keeps one Context for three requests.
Inputs contain at most four characters.
The driver compares success or failure, character positions, semantic values, cache entries, dependency order, schedule presence, and stacks.

The model limits are 50 keys, 1,999 internal steps per request, 127 work items, 63 call-path entries, 63 recursion-stack entries, and 127 entries per schedule.
A generated trace must finish within 800 steps.
These are failure bounds, not filters that exclude faulty states.
A separate Rust test enumerates 30,612 retained-context request pairs and 61,224 parse requests against independent recognizers.

Assume stable input, valid positions, pure deterministic closures, and no caller mutation of Context fields.
Arbitrary closures, all grammars, arbitrary errors, memory safety, and unbounded termination are outside scope.
Nullable `many()` remains a pre-existing nontermination risk.
The empty-recursion-stack conjecture retains a separate counterexample and Rust witnesses with correct observed outputs.
The shortest current model witness is A on empty input.
B on `b`, repeated B, then A retains an additional stack entry after reevaluation.
The lifecycle correction does not change stack management.
Do not treat it as a proved parser invariant.

## Update and prove sensitivity

Read the mapped functions before changing the model.
Evict dependents at both successful expansion completion and failed-seed exit.
Retain their links until a later dependent miss invalidates the inactive seeds.
Follow transitive reverse links before marker insertion.
Keep active call-path seeds and the ordered recursive forward eviction.
Model operation 15 computes the finite reverse closure and orders seed cleanup by key.
Operations 10, 11, and 12 retain explicit forward descent, removal, and schedule cleanup.
Do not add cycle guards, visited sets, or implicit cleanup that the Rust code lacks.
Keep the independent recognizers separate from cache logic.
Preserve distinct values for equal-length candidates.

Run `./scripts/mutate-quint` after changes to the model, driver, or covered algorithm.
The script mutates disposable copies of real Rust files and runs the normal verification command.
It requires the expected failing stage for every mutation.
It restores the stale-dependent lifecycle and requires both public failures and all eight exhaustive mismatches.
Other cases cover missing reverse invalidation, equal growth, missing removal, missing scheduling, and missing recursive eviction.
It also mutates the model comparison and requires the strict-growth invariant to fail.
It leaves the original source hashes unchanged.

If Rust and the model diverge, preserve the trace before deciding which implementation is wrong.
If both agree but the independent oracle fails, preserve the semantic regression.
If a mutation survives, improve a discriminating fixture or reduce the coverage claim explicitly.
Rerun the normal command after the disposable mutation suite and leave production decisions unchanged unless the owner authorizes a fix.
