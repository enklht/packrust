# Stale dependent result correction

The goal was to fix stale dependent parse results and synchronize the existing Quint verification with the corrected Rust lifecycle.
The corrected implementation passes the complete local verification command and all 34 Rust tests.
The correction first passed review as an uncommitted patch.
It later became algorithm commit `01e3dda7e68549e5713830b43db78e9a414dbb88`.
The delivery record in [evidence.md](evidence.md) supersedes the earlier uncommitted status.

## Root cause and correction

A seed is the current result used to expand a recursive parser.
The cache records dependent results that use that seed.
Those results depend on which recursive root starts the computation.

The old growth loop evicted dependents before each candidate evaluation.
Its last unsuccessful or equal-length candidate then repopulated the dependent cache.
The completion path removed dependency schedules without removing those new dependent results.
Later requests reused results from that provisional evaluation.

On `bab`, A grows to `(3, 21)`.
Its last extension stores a B failure at position 3.
The old completion path discards the A-to-B links and leaves that failure cached.
A later independent B request therefore returns a failure instead of `(2, 11)`.

On `baba`, B grows to `(4, 22)`.
Its last extension stores A's fallback `(1, 10)`.
A later independent A request returns that shorter success instead of `(3, 21)`.
The runtime trace records both paths in [packrust-root-cause.log](runs/fix-validation-20261211/packrust-root-cause.log).

The correction changes the dependency lifecycle in three places.
On a cache miss, `Parser::parse` invalidates inactive seeds before installing the new recursion marker.
At successful expansion completion, it evicts dependent results and retains their links.
At a failed-seed exit, it also evicts dependent results and retains their links.

`Context::invalidate_inactive_seeds` follows reverse links through every affected inactive seed.
It collects the complete affected set before changing any schedule.
It sorts those seeds, evicts their transitive dependents, removes their cached results, and clears their schedules.
Active call-path seeds remain available for recursive expansion.
The original forward eviction still follows ordered dependency lists.

For A-then-B, the final A eviction removes provisional B entries.
The later B miss uses the retained links to invalidate inactive A.
B installs its recursion marker before A rebuilds its base result.
B then grows to `ba` without reusing A's previous longest seed.
The reverse order works through the same lifecycle.

The patch keeps repeated cache hits and unrelated cache entries.
It does not clear the entire Context or introduce a second Context during parsing.
The strict growth comparison, error selection, combinators, and `many()` remain unchanged.

```rust
// Parser::parse, before the recursion marker on a miss:
ctx.invalidate_inactive_seeds(key);

// Failed-seed exit and successful expansion completion:
ctx.execute_cache_eviction(key);
// Keep the dependency links until a later dependent miss invalidates the seed.
```

## Rejected candidates

Final eviction alone still failed both public order cases and all eight exhaustive mismatches.
A new B computation still reused A's longest cached result.
The [candidate trace](runs/fix-validation-20261211/packrust-candidate1-runtime.log) records that failure.

Rollback of the last expansion passed `bab` and `baba`, but the unchanged enumeration found 33 mismatches.
The first mismatch was A-then-B on `ba`.
Rollback restored B's earlier failed seed, although an independent B request accepts `ba`.
The sibling public test preserves this distinction.
Both rejected implementations were removed completely.

Fix Root Causes led to the dependency lifecycle correction.
Test Behavior Not Implementation kept expected results at the public API and independent recognizers.
Laziness Protocol kept the correction within existing Context state and parser lifecycle decisions.
Attack the Premise rejected the assumption that completion cleanup alone can preserve every sibling's valid result.
Architect kept dependency selection and removal inside Context, with one cache-miss call from Parser.

## Source and model synchronization

The actual base revision remains `cc4c44d2f725181f6994c047678aed6a3db7275b`.
The corrected algorithm is now committed as `01e3dda7e68549e5713830b43db78e9a414dbb88`.
The historical precommit product patch SHA-256 is `d5d8fbb52e56578183f04bf67fb02ee8a9278a7dbe35660019816820eb3cb053`.
The identity covers the exact binary Git diff for the three covered Rust source files.
[sync.json](sync.json) records its command and the actual source hashes.
No future commit hash is claimed.

The maintenance outcome is `updated`.
The earlier semantic failures were product bugs, rather than model drift.
The model now describes the corrected lifecycle and passes the unchanged semantic properties.

The complete source mapping covers cache hits, recursion markers, scheduling, seed storage, head selection, growth, failed exits, eviction, and cleanup.
It also covers choice error selection, sequence values, raw-child mapping, optional fallback, and nullable fixtures.
The source combinators remain unchanged.
Both independent language/value recognizers remain byte-for-byte unchanged.
The complete Rust input and request enumeration remains unchanged.

Model operations 0, 15, and 16 now separate miss dispatch, inactive-seed invalidation, and marker insertion.
Operation 15 computes the finite reverse closure over 50 possible keys and orders the resulting seeds by key.
The Rust breadth-first scan and that closure select the same inactive seeds.
Neither calculation performs cache deletion implicitly.
Operations 10, 11, and 12 still perform explicit forward descent, cache removal, and schedule cleanup.
Operations 2 and 4 now schedule dependent eviction before expansion exit.
Operation 13 also observes invalidation at those exits.

The supported properties remain `bounds`, `growth`, `invalidation`, `restoration`, `positions`, and `semantics`.
The formerly failing `retainedContextCounterexample` keeps its original `(2, 11)` expectation and now passes.
The default six model tests also pass.

TLC needed a 16 MiB JVM stack for the nested finite closure calculations.
The default JVM stack produced a checker stack overflow, rather than a semantic counterexample.
The [failed checker run](runs/20261211T102831.777188Z/exhaustive-tlc.log) remains available.
No input, request, work, schedule, recursion, or step bound was reduced.
The initial sandboxed compilation attempt lacked loopback access.
The final runs used the same local pinned compiler with loopback access.
They required no separate persistent server or global installation.

## Red and green evidence

The [final normal run](runs/20261211T103451.406291Z/metadata.json) returned status 0 after the mutation suite.
It records the actual base, uncommitted patch identity, source hashes, verification hashes, arguments, bounds, and statuses.
The synchronized source hashes match both that metadata and the final saved files.

The public red result included these exact values:

```text
cached_dependent_matches_fresh_parse ... FAILED
left: Err(ParseError { source: "bab", pos: 3, reason: "expected 'a' got EOF" })
right: Ok((2, 11))
cached_shorter_dependent_matches_fresh_parse ... FAILED
left: Ok((1, 10))
right: Ok((3, 21))
```

The [restored-bug public log](runs/mutations-20261211T103119Z/stale-dependent-lifecycle/public-api-regressions.log) preserves those failures.
The [restored-bug enumeration](runs/mutations-20261211T103119Z/stale-dependent-exhaustive.log) completes all 30,612 pairs and reports eight mismatches.
The [original mismatch table](runs/20261211T100924.717877Z/oracle-counterexamples.tsv) remains unchanged.

The green public result is:

```text
cached_dependent_matches_fresh_parse ... ok
cached_shorter_dependent_matches_fresh_parse ... ok
failed_extension_does_not_restore_a_failed_dependent_seed ... ok
test result: ok. 3 passed; 0 failed; 0 ignored
```

| Completed verification | Result |
| --- | --- |
| Small exhaustive TLC instance | 7,586 generated states, 7,418 distinct states, zero queued states, depth 245 |
| Exhaustive initial domain | Six fixtures, 24 distinct initial states, 156 legal request pairs, alphabet `{a,b,é}`, input length through one |
| Rust/model comparison | 76 traces, 228 requests, 6,976 retained model states |
| Sampled trace seeds | Seeds 42 and 43, 32 sampled traces per seed |
| Fixed traces | Six scenarios under each seed, 12 traces total |
| Full Rust enumeration | 30,612 retained Contexts, 61,224 requests, zero mismatches, input length through four |
| Separate full Rust suite | 34 passed, zero failed, zero ignored, zero filtered |
| Formatting and whitespace | `cargo fmt --check` and `git diff --check` pass |
| Examples | `baab_baab` returns parse success; `arithmetics` evaluates to 79 |

All required trace witnesses remain present.
They include 750 misses, 164 recursion hits, 98 successful cache hits, and 60 failed cache hits.
The growth witnesses include 12 strict advances, 32 equal candidates, six shorter candidates, and eight failed extensions.
Other witnesses include 14 transitive evictions and 102 failed seeds.
The traces also retain schedules, nullable seeds, Unicode input, and repeated requests.
[trace-coverage.log](runs/20261211T103451.406291Z/trace-coverage.log) records every count.

The separate [full Rust log](runs/fix-validation-20261211/all-rust-tests.log) runs `cargo test --locked --offline` with the documented local adapter on PATH.
It runs all seven generated Rust test functions as part of the full suite.
The normal command separately runs those comparisons under both seeds.
No formerly failing regression is skipped or treated as an expected failure.

## Controlled sensitivity

The [mutation summary](runs/mutations-20261211T103119Z/summary.json) reports seven detected mutations.
Each mutation changes a disposable copy and invokes the normal command.
The original source hashes remain unchanged after the suite.

| Mutation | Detection |
| --- | --- |
| Restore the original stale-dependent lifecycle | Both public order cases fail; the separate full enumeration reproduces all eight original mismatches |
| Remove reverse invalidation | Public retained-context regressions fail |
| Rust `<` to `<=` | Independent fixture stage times out on equal-length growth |
| Remove dependent cache removal | Independent direct fixture fails |
| Remove dependency scheduling | Independent direct fixture fails |
| Remove recursive forward eviction descent | Independent indirect fixture fails |
| Model `<` to `<=` | The strict-growth invariant fails on the distinct-value tie fixture |

The suite requires the expected failing stage and status for each Rust mutation.
Missing tools or unrelated failures cannot count as detection.
The final normal command passes after all disposable copies are removed.

## Separate stack observation and limits

The `recursionStackEmpty` conjecture still fails.
The shortest current TLC counterexample has 68 states.
It requests A at position zero on empty input, returns the expected failure, and retains one B key on `lr_stack`.
The Rust witness reproduces it.

A second witness requests B on `b`, repeats B, then requests A in the same Context.
It retains one B key after each B request and two after A reevaluates the component.
The expected outputs remain failures for B and `(1, 10)` for A.
The updated private observation assertion records reevaluation, rather than masking an output failure.
No independent recognizer needed correction.
The product patch does not change stack management.
These witnesses establish a bookkeeping observation without demonstrated output harm or nontermination.

Assumptions remain stable input, valid character positions, pure deterministic closures, and no caller mutation of public Context fields.
The finite checks do not prove correctness for arbitrary closures, every grammar, arbitrary errors, memory safety, or unbounded termination.
Rust/model state comparison occurs at completed requests.
The 76 traces are sampled and fixed coverage, rather than exhaustive exploration through four characters.
The Rust enumeration supplies exhaustive fixture output coverage over that larger domain.
Nullable `many()` remains a pre-existing termination risk and stays outside this change.

The documented bootstrap reports existing high-severity advisories for transitive tooling dependency `tar` 7.5.24.
The [audit JSON](runs/fix-validation-20261211/npm-audit.json) records the package and advisories.
No exploitability assessment or dependency update forms part of this parser correction.
The pinned tool and dependency identities remain unchanged.

## CI and changed files

The new `verify` CI job uses the documented local bootstrap and normal verification commands.
It pins Rust 1.100.1 and the checkout action revision `11bd71901bbe5b1630ceea73d27597364c9af683`.
A live `git ls-remote` lookup matched that action revision to `v4.2.2`.
The job grants read-only contents access and has a 15-minute timeout.
The original build job retains compilation.
All Rust tests move to the verification job, which also runs the generated comparisons and complete retained-context enumeration.

The bootstrap and job-equivalent normal command pass locally.
The workflow YAML, event names, permissions, commands, timeout, and immutable action references pass local structure assertions.
Remote CI remains unrun because nothing was pushed.
[final-audit.json](runs/fix-validation-20261211/final-audit.json) records local structure and source identity assertions.

| File and line | Change |
| --- | --- |
| [src/lib.rs:87](../../src/lib.rs#L87) | Invalidate inactive seeds before marker insertion |
| [src/lib.rs:103](../../src/lib.rs#L103) | Evict dependents on failed-seed exit |
| [src/lib.rs:128](../../src/lib.rs#L128) | Evict final candidate dependents while retaining links |
| [src/context.rs:74](../../src/context.rs#L74) | Collect and invalidate inactive seeds through reverse dependency links |
| [tests/memo_context.rs:24](../../tests/memo_context.rs#L24) | Keep the original failure regression and add the `baba` and `ba` siblings |
| [memo.qnt:158](memo.qnt#L158) | Model reverse closure and the corrected exit lifecycle |
| [driver.rs:381](driver.rs#L381) | Preserve accurate separate stack witnesses |
| [scripts/verify-quint:61](../../scripts/verify-quint#L61) | Record patch identity and hashes; require corrected behavior to pass |
| [scripts/mutate-quint:19](../../scripts/mutate-quint#L19) | Detect the restored product bug and the updated sensitivity targets |
| [.github/workflows/rust.yml:22](../../.github/workflows/rust.yml#L22) | Add the pinned verification job and move full testing into it |
| [README.md](README.md), [evidence.md](evidence.md), [sync.json](sync.json) | Explain the correction and preserve history and actual synchronization identities |
| [Verification skill](../../.agents/skills/verify-recursive-memoization/SKILL.md) | Describe the corrected lifecycle, unchanged bounds, and sensitivity requirements |
| [decisions.tsv](decisions.tsv) | Append the rejected candidates and evidence-backed decisions |

The original uncommitted tool installation, dependency files, model infrastructure, public test, and observation getter remain present.
[The initial source snapshot](runs/fix-validation-20261211/before/) preserves the files changed during this continuation.
At the precommit review, no commit, push, pull request, deployment, or global tool installation occurred.
The precommit [Git status](runs/fix-validation-20261211/git-status.txt) records the complete saved worktree state.
The index was empty at that precommit review.
