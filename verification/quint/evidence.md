# Verification evidence

The authorized stale-dependent correction now passes the normal local command.
The detailed [fix report](fix-report.md) explains the root cause, patch, synchronization, sensitivity, and limits.

## Committed algorithm delivery

The corrected algorithm is committed as `01e3dda7e68549e5713830b43db78e9a414dbb88`.
Its exact staged snapshot passed all 24 product Rust tests before the commit.
The verification integration adds test-only source observations and does not change that algorithm.
[sync.json](sync.json) records the committed algorithm revision and the complete synchronized source hashes.
The runtime verification records the actual commit under test rather than a future hash.

The owner later authorized a new branch, commits, and a push to the existing public `enklht/packrust` repository.
That authorization supersedes the earlier local-only delivery constraint.
The earlier run records below retain their historical revisions and uncommitted patch identities.
Downloaded tools and generated run directories remain excluded from Git.
Final delivery checks are retained locally in `runs/delivery-20261211`.

## Precommit corrected run

The final command `./scripts/verify-quint` returned status 0 after the disposable mutation suite.
[Final metadata](runs/20261211T103451.406291Z/metadata.json) records the actual source hashes and uncommitted patch identity.
The actual base remains `cc4c44d2f725181f6994c047678aed6a3db7275b`.
[sync.json](sync.json) records the exact synchronized source and model identities.

TLC completes with 7,586 generated states, 7,418 distinct states, zero queued states, and depth 245.
The unchanged initial domain has six fixtures, 24 distinct initial states, and 156 legal request pairs.
Rust/model comparison passes 76 traces, 228 requests, and 6,976 retained model states.
Every required branch witness remains present.
The full Rust enumeration passes all 30,612 request pairs and 61,224 requests with zero mismatches.
A separate complete Rust suite passes all 34 tests without filtering or ignored tests.
Formatting, whitespace, and both examples pass.

The [controlled mutation summary](runs/mutations-20261211T103119Z/summary.json) detects all seven cases.
Restoring the old lifecycle fails both public order regressions and reproduces all eight original exhaustive mismatches.
Other cases detect missing reverse invalidation, equal growth, missing removal, missing scheduling, missing transitive eviction, and broken model growth.
All mutations remain confined to removed disposable copies.

The separate empty-stack conjecture still fails with correct observed parser outputs.
Its shortest current counterexample requests A on empty input and retains one B key.
The Rust witnesses preserve that observation and the additional entry after component reevaluation on `b`.
No independent recognizer or supported semantic property changed.

The new CI job uses the locally validated bootstrap and normal command with a pinned action revision.
The local bootstrap, workflow structure, and job-equivalent command pass.
Remote CI remains unrun.
The bootstrap also reports existing advisories for the pinned transitive tooling dependency `tar` 7.5.24.
The [audit JSON](runs/fix-validation-20261211/npm-audit.json) preserves that separate dependency observation.

## Preserved report from before the correction

The remaining text is the unchanged historical report.
Its present-tense findings describe the earlier source, not the corrected implementation.

The goal was to verify recursive parsing and memoization with TLA+ logic in Quint and compare the model with real Rust executions.
The verification is implemented locally and finds a current parser bug.
The production algorithm remains unchanged.

## Final command

```sh
./scripts/verify-quint
```

The final run returned status 1.
Its Rust enumeration returned status 101 after finding eight independent-oracle mismatches.
The command did not report overall correctness.

The complete evidence directory is [runs/20261211T100924.717877Z](runs/20261211T100924.717877Z).
Its [metadata](runs/20261211T100924.717877Z/metadata.json) records every command, status, bound, version, seed, and source hash.
Downloaded tools, generated traces, checker output, and build output remain ignored.
This report and the runnable tests preserve the findings for review.

## Current output bug

The public API test is [cached_dependent_matches_fresh_parse](../../tests/memo_context.rs).
It constructs both roots with exported `lazy`, `char`, and parser combinators.
It uses no private observation method or generic fixture builder.

The grammar equations are:

```text
A = B b / b
B = B a / A a
A language = b (a+ b)*
B language = b (a+ b)* a+
value(a) = 1
value(b) = 10
```

Fresh A on `bab` returns `Ok((3, 21))`.
Fresh B on `bab` returns `Ok((2, 11))`.
After A parses `bab`, B in the same Context returns an error at position 3.
The error reason is `expected 'a' got EOF`.
The failed final extension leaves a dependent B result in the cache.

The Quint machine reproduces the same stale result.
Its explicitly failing `retainedContextCounterexample` test requires the independent B result `(2, 11)`.
Rust/model agreement therefore does not establish semantic correctness for this execution.

The complete Rust enumeration exercised 30,612 retained-context request pairs and 61,224 parse requests.
It covered every input through four characters over `{a,b,é}` and every legal ordered request pair in the six fixture graphs.
It completed the enumeration before reporting failure.
The [counterexample TSV](runs/20261211T100924.717877Z/oracle-counterexamples.tsv) contains all eight mismatches.

| Input | First root and character position | Second root and character position | Actual second result | Independent expectation |
| --- | --- | --- | --- | --- |
| `bab` | A, 0 | B, 0 | Failure at 3 | `(2, 11)` |
| `baba` | B, 0 | A, 0 | `(1, 10)` | `(3, 21)` |
| `baab` | A, 0 | B, 0 | Failure at 4 | `(3, 12)` |
| `abab` | A, 1 | B, 1 | Failure at 4 | `(3, 11)` |
| `bbab` | A, 1 | B, 1 | Failure at 4 | `(3, 11)` |
| `ébab` | A, 1 | B, 1 | Failure at 4 | `(3, 11)` |
| `babb` | A, 0 | B, 0 | Failure at 3 | `(2, 11)` |
| `babé` | A, 0 | B, 0 | Failure at 3 | `(2, 11)` |

## Separate bookkeeping observation

The `recursionStackEmpty` conjecture fails in the small exhaustive instance.
TLC returned invariant-violation status 12 and preserved its shortest trace in the run directory.
The Rust witness requests B on `b`, repeats B, then requests A in the same Context.
One B key remains on `lr_stack` while these outputs match their independent expectations.
This observation does not demonstrate incorrect output or nontermination in that witness.
It remains separate from the supported call-path restoration invariant.

## Tool identities

| Tool | Exact identity |
| --- | --- |
| Quint | `0.35.0`, pinned by npm package and lock |
| Quint Connect | `0.1.2`, exact Rust dependency with Cargo lock |
| Node | `v26.15.0`, local checksum-pinned archive |
| Java | Temurin `21.0.13.1+2-LTS`, local checksum-pinned JRE |
| Apalache compiler | `0.62.4`, build `7954daf` |
| TLC | Bundled in Apalache 0.62.4, final banner `TLC2 Version 2026.12.11.100933` |
| TLC/Apalache jar SHA-256 | `e5223915507b65cc5f1638bd037ede60f8a4fc1644aff46355779f9b05df9262` |
| Rust | `rustc 1.100.1 (20ddd0171 2026-11-25)` |

[toolchain.json](toolchain.json) pins all archive URLs, archive checksums, and installed executable checksums.
The bootstrap compares the JRE archive with the checksum from official Adoptium metadata.
The Node archive matches the official Node release checksum.
The Apalache archive matches the GitHub release asset digest.
The setup adds no global dependencies.

The [official MBT documentation](https://quint.sh/docs/model-based-testing) recommends Quint Connect and deprecates the older Rust replay tutorial.
The implementation uses Quint Connect rather than rebuilding its replay engine.
The local adapter selects the TypeScript simulator and preserves traces before Quint Connect deletes its temporary files.
The [CLI documentation](https://quint.sh/docs/quint) distinguishes random simulation from exhaustive checking.
Installed `--help` output and actual executions established the exact behavior of version 0.35.0.

## Completed checks

The six Quint tests pass for direct growth, distinct-value ties, indirect recursion, failed seeds, nullable bases, and failed extensions.
The small TLA+ instance checks bounds, strict growth, transitive invalidation, positions, call-path restoration, and independent semantic expectations.
TLC completes its full reachable-state search with deadlock detection enabled.
It generates 3,839 states, finds 3,671 distinct states, and leaves zero states on the queue.
The complete search depth is 133.

That exhaustive instance covers six fixed grammars, all inputs through one character, and two requests in one retained Context.
It uses alphabet `{a,b,é}`, every valid start position, and both exposed roots where applicable.
The instance contains 24 distinct initial states and 156 legal request pairs.
It does not contain the three-character `bab` counterexample.

TLC uses one worker, seed 42, fingerprint index 0, and a 2 GiB heap.
Its process timeout is 120 seconds.
The model checks limits of 50 keys, 1,999 internal steps per request, 127 work items, and 127 entries per schedule.
Call-path and recursion-stack limits are 63 entries each.
Bounds are invariant failures, not guards that exclude bad transitions.

Quint Connect passes 64 sampled traces under seeds 42 and 43, plus 12 fixed scenario traces.
Each sampled seed uses 32 traces. Each fixed scenario runs once under each seed.
The total is 76 traces, 228 requests, and 4,632 retained model states.
Each trace keeps its Context for three requests and uses input through four characters.
Every trace must complete within 800 steps.
The simulator checks the model invariants while producing these traces.
Rust comparison includes outcomes, positions, values, all cache entries, ordered schedules, schedule presence, and both stacks.

| Required trace witness | Observed count |
| --- | --- |
| Cache miss | 764 |
| Recursion-marker hit | 164 |
| Successful cache hit | 106 |
| Failed cache hit | 56 |
| Strict growth candidate | 12 |
| Equal-length candidate | 40 |
| Shorter candidate | 6 |
| Failed extension | 4 |
| Failed seed | 94 |
| Transitive eviction | 4 |
| Trace with retained schedules | 50 |
| Trace with repeated requests | 56 |
| Trace with Unicode input | 28 |
| Nullable-base trace | 18 |

These traces are sampled and fixed-example coverage, not an exhaustive proof of Rust correctness.
The separate larger Rust enumeration is exhaustive only for its stated fixture and request domain.

All 21 original Rust tests pass across the unit and integration test runs.
The new public regression fails as expected for the current finding.
The larger new enumeration fails after recording its eight mismatches.
`cargo fmt --check` and `git diff --check` pass.

## Mutation sensitivity

The final mutation run is [mutations-20261211T100055Z](runs/mutations-20261211T100055Z).
Its [summary](runs/mutations-20261211T100055Z/summary.json) records all five detections.
Four cases modify real Rust source in disposable repository copies and run `./scripts/verify-quint`.
Each fails before the known baseline semantic regression.
The mutation runner compares original source hashes after cleanup.

| Mutation | Detection |
| --- | --- |
| Real Rust `<` to `<=` | Tie fixture reaches the 60-second command timeout |
| Real Rust cache removal omitted | Direct `aaa` returns `(1, 1)` instead of `(3, 3)` |
| Real Rust dependency scheduling omitted | Direct `aaa` returns `(1, 1)` instead of `(3, 3)` |
| Real Rust recursive eviction descent omitted | Indirect `baab` returns `(1, 10)` instead of `(4, 22)` |
| Model `<` to `<=` | The `growth` invariant fails on the distinct-value tie trace |

Every mutation remains confined to disposable copies or ignored evidence files.
The original Rust and Quint source hashes remain unchanged after the mutation run.
The final normal command then reproduced the same baseline findings.

## Changes and remaining work

The algorithm synchronization revision is `cc4c44d2f725181f6994c047678aed6a3db7275b`.
Removing the test-only additions from `src/lib.rs` and `src/context.rs` produces byte-identical files to HEAD.
`src/combinators.rs` matches HEAD exactly.

The changes add the Quint model, independent recognizers, Rust driver, public regression, trace coverage requirements, local tools, and reproducible commands.
They also add the project-local verification skill, source mapping, this evidence report, and [decision record](decisions.tsv).
The dependency manifests and locks pin the official integration.
The Git ignore rules exclude tools and generated artifacts.

The final branch remains `main` at the synchronization revision.
The index remains clean. Five tracked files differ and fifteen new files remain untracked.
All changes remain unstaged and uncommitted.
No commit, push, PR, remote refresh, or product algorithm fix occurred.
No CI job was added because the required local command does not pass.
Resolving the product bug requires a separate authorized algorithm change.

Coverage assumes stable input, valid character positions, deterministic pure semantics, and no external mutation of Context fields.
It does not cover all grammars, arbitrary closures, arbitrary errors, memory safety, or unbounded termination.
The model exposes internal transitions, while Rust comparison observes completed requests.
Nullable `many()` remains a pre-existing nontermination risk and stays outside termination claims.

Model the Domain shaped the explicit evaluator and ordered dependency state.
Test Behavior, Not Implementation shaped the independent language recognizers and public API regression.
Prove It Works shaped the real Rust comparisons, exhaustive run, and mutation tests.
No helper agents or external reviewers were used, as requested.

## Exact changed files

- `.gitignore`
- `Cargo.lock`
- `Cargo.toml`
- `src/context.rs`
- `src/lib.rs`
- `.agents/skills/verify-recursive-memoization/SKILL.md`
- `scripts/bootstrap-quint`
- `scripts/mutate-quint`
- `scripts/verify-quint`
- `tests/memo_context.rs`
- `verification/quint/README.md`
- `verification/quint/decisions.tsv`
- `verification/quint/driver.rs`
- `verification/quint/evidence.md`
- `verification/quint/memo.qnt`
- `verification/quint/package-lock.json`
- `verification/quint/package.json`
- `verification/quint/quint`
- `verification/quint/toolchain.json`
- `verification/quint/trace_coverage.py`
