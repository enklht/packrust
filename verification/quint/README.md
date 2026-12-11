# Recursive memoization verification

This verification passes against the corrected recursive memoization lifecycle.
The retained-context regression keeps its original expected output.
Historical failures remain in [evidence.md](evidence.md).

On `bab`, A accepts `bab` and B accepts `ba`.
After A runs, B also succeeds in the same `Context`.
A fresh B request succeeds at character position 2 with value 11.
[The public API regression](../../tests/memo_context.rs) uses exported constructors and combinators.
It does not use the generic fixture builder or private observation methods.

## Run

Run this command from the repository root:

```sh
./scripts/verify-quint
```

The command typechecks the model, runs its tests, exhaustively explores a small instance, and compares model traces with Rust.
It also runs the original Rust tests, the new regressions, formatting, and the diff whitespace check.
The final Rust enumeration requires zero independent-oracle mismatches.
The formerly failing model and public API tests must pass.
The separate stack conjecture remains an expected bookkeeping observation.

If tools are missing, install the pinned local tools first:

```sh
./scripts/bootstrap-quint
```

The bootstrap requires Linux x86_64, Python 3, curl, tar, Cargo, and a Rust compiler with edition 2024 support.
It downloads Node 26.15.0, Temurin JRE 21.0.13.1+2, and Apalache 0.62.4 into the ignored `.tools` directory.
It compares archive and executable SHA-256 checksums with [toolchain.json](toolchain.json).
The Node checksum comes from its official release list.
The JRE checksum comes from Adoptium release metadata.
The Apalache checksum matches the GitHub release asset digest.
It installs Quint 0.35.0 with the local npm lock and fetches the locked Rust dependencies.
It adds no global dependencies.

Each verification run creates an ignored `runs/<UTC timestamp>/` directory.
That directory contains command arguments, statuses, versions, source hashes, bounds, traces, counterexamples, and checker logs.
Missing tools, checksum errors, timeouts, unfinished traces, bound violations, and comparison errors fail the command.
The command does not skip these failures.

## Integration

The [current Quint MBT documentation](https://quint.sh/docs/model-based-testing) recommends Quint Connect for Rust.
Its older manual replay tutorial is deprecated.
This project uses the official `quint-connect` 0.1.2 crate and its `Driver`, `State`, and `quint_run` interfaces.
The selected library provides a practical integration, so a replacement replay framework is unnecessary.

The local [quint adapter](quint) selects the TypeScript simulator backend and retains the generated traces.
It rejects traces that fail to complete three requests within 800 model steps.
It removes terminal repetitions after the third completed request without removing earlier transitions.
Quint Connect still reads and replays the traces itself.
The adapter also avoids an implicit download of Quint's native simulator.

The [CLI manual](https://quint.sh/docs/quint) separates simulation from model checking.
The runner uses `quint compile --target tlaplus` and then invokes TLC from the pinned Apalache jar.
Quint 0.35.0 writes TLA+ to stdout. Its `--out` argument writes the compilation record as JSON.
The runner captures the TLA+ module from stdout.
The Quint 0.35.0 TLC wrapper supplies `-deadlock`, which disables TLC deadlock detection.
The direct TLC invocation preserves deadlock detection and uses one worker, seed 42, and fingerprint index 0.
It uses a 2 GiB heap and a 16 MiB JVM stack.
Compilation uses a local Apalache server on port 18822.

## State and source mapping

The original base revision is `cc4c44d2f725181f6994c047678aed6a3db7275b`.
The corrected algorithm revision is `01e3dda7e68549e5713830b43db78e9a414dbb88`.
The verification integration adds only test modules and an observation getter to the covered Rust source.
[sync.json](sync.json) records that committed algorithm, actual source hashes, and the historical precommit patch identity.
Every run independently records its actual HEAD revision, any uncommitted source patch, and the actual source hashes.
No future commit is claimed as synchronized.

The model is one sequential machine with explicit evaluator continuations.
The `cache` contains absence, recursion markers, failures, or successful position/value pairs.
The `path` and `lr` sequences preserve order and duplicates.
The `schedules` lists preserve dependency order and duplicates.
The `scheduled` set distinguishes an absent schedule from an existing empty schedule.
The `work` sequence holds parser, raw evaluation, eviction, and cleanup continuations.
All keys use `node * 5 + character_position`.

| Model operation | Rust source and behavior |
| --- | --- |
| 0 | `Parser::parse` cache hit, recursion hit, dependency scheduling, or miss dispatch |
| 15 | `Context::invalidate_inactive_seeds`, reverse dependency closure and ordered seed invalidation |
| 16 | `Parser::parse` recursion marker insertion and call-path push after invalidation |
| 1 | Fixture raw parser evaluation, with child calls matching the relevant combinator |
| 2 | `Parser::parse` seed storage and nearest-head selection, with eviction before a failed-seed exit |
| 3 | Growth loop before eviction and candidate evaluation |
| 4 | Strict candidate acceptance, or final dependent eviction before return of the earlier best result |
| 5 | Final call-path and recursion-stack pops |
| 6, 8 | `Parser::or` ordered choice and farthest-error selection |
| 7, 9 | `Parser::and` with a pure sum, or `Parser::map` with a raw child |
| 10, 11 | `Context::execute_cache_eviction`, recursive descent before cache removal |
| 12 | `Context::clear_cache_eviction_schedule`, schedule removal before recursive descent |
| 13 | Observation after eviction, before candidate evaluation or expansion exit |
| 14 | `Parser::opt` fallback at the original position |

Eviction expands each cloned list into ordered descent/removal continuations.
It does not replace recursion with an assumed-correct transitive deletion.
Cycles and active-entry removal remain possible model states.
Forward eviction has no visited-set guard that excludes them. Continued descent eventually violates an explicit work or step bound.
Cleanup removes a schedule before descending, as Rust does.
Successful and failed seeds retain dependency links after evicting dependent results.
A cache miss finds all inactive seeds that depend on the requested key, including through other inactive seeds.
The Rust scan visits each affected key once and sorts the resulting seed keys.
Model operation 15 computes the same finite reverse closure in at most 50 rounds.
It then schedules eviction, seed removal, and link cleanup in ascending key order.
Active call-path seeds remain available for recursive growth.
Forward eviction still descends the original ordered dependency lists without a cycle guard.

The Rust driver builds six fixed graphs using real `Parser::new` closures and real `Parser::parse` calls.
Alias nodes represent lazy parser delegation. Map nodes bypass the child cache by calling its raw parser.
Sequence nodes combine pure integer values.
The public API regression and existing recursion tests separately exercise ordinary combinator construction.
The model does not establish equivalence for every possible combinator graph.

At every completed request, Quint Connect compares the result and a canonical state snapshot.
The snapshot includes all cache entries, ordered dependency lists, schedule presence, call path, and recursion stack.
Success and failure positions and semantic values must match exactly.
Failure values use two reason tags for recursion and terminal failure.
Intermediate Rust instructions do not expose snapshots. The model's internal steps stutter in the driver until the request completes.

## Properties and bounds

| Property | Meaning |
| --- | --- |
| `bounds` | The model stays within declared representation and execution limits |
| `growth` | Every accepted replacement advances the best character position strictly |
| `invalidation` | Scheduled transitive dependents are absent after eviction, before candidate evaluation |
| `restoration` | Each pop matches its frame and each completed request restores the empty call path |
| `positions` | Every cached success ends within the stable input |
| `semantics` | Completed results agree with independent recognizers for the six fixed grammars |

The independent recognizers read no cache state.
A small finite-state recognizer handles the indirect grammar.
Literal prefix scans handle the direct grammar and optional-base grammar.
The tie grammar returns 0 on `a`, although its recursive candidate returns 1 at the same position.
Empty input handles the nullable grammar without repetition.

The exhaustive TLC instance covers all six grammars, all inputs through one character, and all legal request pairs in one Context.
The alphabet is `{a, b, é}`. The indirect and failed-seed fixtures each expose two roots.
All start positions from zero through input length are available.
The runner changes only the initial input domain and external request count when it creates this instance.
It does not constrain faulty internal states out of the search.

The model limits are 50 keys, 1,999 internal steps per request, 127 work items, 63 call-path entries, and 63 recursion-stack entries.
Each schedule holds at most 127 entries.
These limits are checked invariants, rather than action guards.
The generated traces also require completion within 800 total steps.

Simulation uses seeds 42 and 43, with 32 sampled traces per seed.
Six fixed scenario traces run under each seed as well.
The total is 76 traces and 228 requests, each trace with one retained Context.
Inputs have at most four characters. Each trace contains three requests.
[trace_coverage.py](trace_coverage.py) requires witnesses for every listed cache, growth, failure, tie, and eviction branch.
Simulation is sampled coverage, not exhaustive verification.

A separate Rust test enumerates every input through four characters and every ordered legal request pair.
It exercises 30,612 Contexts and 61,224 parse requests against the independent recognizers.
This is exhaustive fixture enumeration, not a proof about arbitrary Rust closures or grammars.

## Corrected lifecycle

The old final unsuccessful or equal-length expansion left results computed from a provisional seed in the cache.
It then removed the links that identified those dependent results.
On `bab`, A kept its longest result, but B kept a failure from A's final extension.
On `baba`, B kept its longest result, but A kept a shorter success.

The correction evicts dependents on both successful expansion completion and failed-seed exit.
It retains dependency links after that eviction.
Before a dependent cache miss installs its recursion marker, it invalidates the inactive seeds that depend on that key.
The operation follows transitive reverse links and removes their schedules after eviction.
It leaves active seeds available for recursive growth.
Repeated requests for a retained head still use memoization.
Unrelated cache entries remain available.

Final eviction alone fails because a new B computation still reuses A's longest seed.
Rollback of the final expansion also fails because an earlier dependent seed can itself be invalid.
The public `ba` test preserves that distinction.
The independent language/value recognizers and complete enumeration domain remain unchanged.

The `recursionStackEmpty` conjecture still fails separately.
Its shortest current model trace requests A on empty input and leaves one B key after the failed result.
The Rust witness reproduces that state.
A second witness requests B on `b`, repeats B, then requests A.
It retains one B entry after each B request and two after A reevaluates the component.
These witnesses produce the expected outputs, so they demonstrate no output harm.
The implementation does not change `lr_stack` management.

## CI

The `verify` job in [rust.yml](../../.github/workflows/rust.yml) installs Rust 1.100.1 and uses the documented bootstrap and verification commands.
The bootstrap installs the pinned verification tools inside the checkout.
The checkout action uses an immutable revision.
The existing build job retains compilation, and the verification job runs every Rust test plus the model comparisons.
Local command equivalence and workflow structure are validated locally.
No remote CI result is claimed.

## Mutation evidence

Run the controlled sensitivity suite from the repository root:

```sh
./scripts/mutate-quint
```

It changes real source files in disposable copies and invokes the normal verification command.
It requires an identified failing stage for every mutation.
The reintroduced stale lifecycle must fail both public regressions and reproduce all eight original exhaustive mismatches.
The original source files must retain their hashes after the run.

| Mutation | Required witness |
| --- | --- |
| Original stale-dependent lifecycle restored | Both public order regressions fail and the full enumeration reports eight mismatches |
| Reverse seed invalidation omitted | Public retained-context behavior fails |
| Rust `<` to `<=` | Tie fixture exceeds the command timeout |
| Rust cache removal omitted | Direct `aaa` returns position 1 instead of 3 |
| Rust dependency scheduling omitted | Direct `aaa` returns position 1 instead of 3 |
| Rust recursive eviction descent omitted | Indirect `baab` returns `(1, 10)` instead of `(4, 22)` |
| Model `<` to `<=` | `growth` fails on the distinct-value tie trace |

## Limits and maintenance

Assumptions are stable input, valid character positions, pure deterministic closures, and no caller mutation of public Context fields.
Error formatting, arbitrary error text, arbitrary closures, every grammar graph, memory safety, and unbounded termination remain outside coverage.
The six fixed graphs do not enumerate all recursive grammars.
The model checks internal transitions, but Rust comparison occurs at completed requests.
The small exhaustive instance does not contain the three-character `bab` counterexample.
The larger fixed test and Rust enumeration now require the corrected results separately.

`many()` with a nullable child remains a pre-existing termination risk.
Its loop accepts a successful child at the same position forever.
Nullable repetition is outside all termination claims here.

Use `/statechart` when interpreting each TLA+ result, including the known counterexamples.
Use `/maintain-formal-verification-skill` after changes to the mapped parser or Context functions.
Read the [local verification skill](../../.agents/skills/verify-recursive-memoization/SKILL.md) before updating the synchronization revision.
