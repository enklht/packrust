use crate::{CacheEntry, Context, Parser};
use quint_connect::{Config, Driver, Result, State, Step, quint_run, switch};
use serde::Deserialize;
use std::{cell::OnceCell, rc::Rc};

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct Outcome {
    tag: i64,
    pos: usize,
    value: i64,
}

impl Outcome {
    fn absent() -> Self {
        Self {
            tag: -2,
            pos: 0,
            value: 0,
        }
    }

    fn from_result(r: crate::ParseResult<i64>) -> Self {
        match r {
            Ok((pos, value)) => Self { tag: 1, pos, value },
            Err(e) => Self {
                tag: 0,
                pos: e.pos,
                value: if e.reason == "failed to resolve left recursion" {
                    1
                } else {
                    2
                },
            },
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct Observation {
    results: Vec<Outcome>,
    cache: Vec<Outcome>,
    schedules: Vec<Vec<usize>>,
    active: Vec<bool>,
    path: Vec<usize>,
    lr: Vec<usize>,
}

impl Default for Observation {
    fn default() -> Self {
        Self {
            results: vec![],
            cache: vec![Outcome::absent(); 50],
            schedules: vec![vec![]; 50],
            active: vec![false; 50],
            path: vec![],
            lr: vec![],
        }
    }
}

// Each tuple is (operator, first child, second child, terminal value).
fn grammar(f: usize) -> Vec<(usize, usize, usize, i64)> {
    match f {
        0 => vec![
            (0, 1, 0, 0),
            (1, 2, 4, 0),
            (2, 0, 4, 0),
            (3, 0, 0, 1),
            (3, 0, 0, 1),
        ],
        1 => vec![(0, 1, 0, 0), (1, 2, 3, 0), (4, 0, 0, 0), (3, 0, 0, 0)],
        2 => vec![
            (0, 1, 0, 0),
            (1, 2, 5, 0),
            (2, 4, 5, 0),
            (5, 0, 0, 0),
            (0, 6, 0, 0),
            (3, 1, 0, 10),
            (1, 7, 8, 0),
            (2, 4, 9, 0),
            (2, 0, 9, 0),
            (3, 0, 0, 1),
        ],
        3 => vec![(0, 1, 0, 0), (0, 0, 0, 0), (1, 0, 3, 0), (3, 2, 0, 7)],
        4 => vec![(0, 1, 0, 0), (1, 2, 3, 0), (4, 0, 0, 0), (5, 0, 0, 0)],
        5 => vec![(0, 1, 0, 0), (2, 2, 3, 0), (6, 0, 0, 0), (3, 0, 0, 1)],
        _ => panic!("unknown grammar"),
    }
}

fn parsers(f: usize) -> Vec<Parser<i64>> {
    let table: Rc<OnceCell<Vec<Parser<i64>>>> = Rc::new(OnceCell::new());
    let nodes = grammar(f)
        .into_iter()
        .enumerate()
        .map(|(n, (op, a, b, value))| {
            let table = table.clone();
            Parser::new(
                format!("node{n}"),
                Rc::new(move |pos, ctx| {
                    let ps = table.get().unwrap();
                    match op {
                        0 => ps[a].parse(pos, ctx),
                        1 => {
                            let e1 = match ps[a].parse(pos, ctx) {
                                ok @ Ok(_) => return ok,
                                Err(e) => e,
                            };
                            let e2 = match ps[b].parse(pos, ctx) {
                                ok @ Ok(_) => return ok,
                                Err(e) => e,
                            };
                            Err(if e1.pos >= e2.pos { e1 } else { e2 })
                        }
                        2 => {
                            let (p, left) = ps[a].parse(pos, ctx)?;
                            let (p, right) = ps[b].parse(p, ctx)?;
                            Ok((p, left + right))
                        }
                        3 => {
                            if ctx.source.get(pos) == Some(&['a', 'b', 'é'][a]) {
                                Ok((pos + 1, value))
                            } else {
                                Err(ctx.error_at(pos, "character"))
                            }
                        }
                        4 => (ps[a].raw_parser)(pos, ctx).map(|(p, v)| (p, v + 1)),
                        5 => Ok((pos, value)),
                        6 => Ok(ps[a].parse(pos, ctx).unwrap_or((pos, 0))),
                        _ => unreachable!(),
                    }
                }),
            )
        })
        .collect::<Vec<_>>();
    assert!(table.set(nodes.clone()).is_ok());
    nodes
}

#[derive(Default)]
struct MemoDriver {
    fixture: usize,
    parsers: Vec<Parser<i64>>,
    ctx: Option<Context>,
    pending: Option<(usize, usize)>,
    obs: Observation,
}

impl MemoDriver {
    fn init(&mut self, f: usize, len: usize, code: usize) {
        assert!(f < 6 && len <= 4 && code <= 80);
        let source = (0..len)
            .map(|i| ['a', 'b', 'é'][(code / 3usize.pow(i as u32)) % 3])
            .collect::<String>();
        self.parsers = parsers(f);
        self.fixture = f;
        self.ctx = Some(Context::new(source));
        self.pending = None;
        self.obs = Observation::default();
    }

    fn complete(&mut self) {
        let (n, p) = self.pending.take().expect("request before completion");
        let ctx = self.ctx.as_mut().unwrap();
        let r = self.parsers[n].parse(p, ctx);
        assert_eq!(
            r.as_ref().ok().copied(),
            reference(self.fixture, n, &ctx.source, p),
            "independent language/value oracle, fixture {}, node {n}, position {p}, input {:?}",
            self.fixture,
            ctx.source
        );
        self.obs.results.push(Outcome::from_result(r));
        self.obs.cache.fill(Outcome::absent());
        self.obs.schedules.fill(vec![]);
        self.obs.active.fill(false);
        let symbolic = |(id, pos): (usize, usize)| {
            self.parsers
                .iter()
                .position(|p| p.id == id)
                .expect("known parser")
                * 5
                + pos
        };
        for (&k, v) in &ctx.cache {
            let entry = v.downcast_ref::<CacheEntry<i64>>().unwrap();
            self.obs.cache[symbolic(k)] = match entry {
                CacheEntry::LeftRecursion => Outcome {
                    tag: -1,
                    pos: 0,
                    value: 0,
                },
                CacheEntry::Result(r) => Outcome::from_result(r.clone()),
            };
        }
        let (path, schedules) = ctx.verification_state();
        self.obs.path = path.iter().map(|&k| symbolic(k)).collect();
        self.obs.lr = ctx.lr_stack.iter().map(|&k| symbolic(k)).collect();
        for (&k, ds) in schedules {
            self.obs.active[symbolic(k)] = true;
            self.obs.schedules[symbolic(k)] = ds.iter().map(|&d| symbolic(d)).collect();
        }
    }
}

fn reference(f: usize, n: usize, chars: &[char], p: usize) -> Option<(usize, i64)> {
    match f {
        0 | 5 => {
            let count = chars[p..].iter().take_while(|&&c| c == 'a').count();
            (count > 0).then_some((p + count, count as i64))
        }
        1 => (chars.get(p) == Some(&'a')).then_some((p + 1, 0)),
        3 => (n == 2 && chars.get(p) == Some(&'é')).then_some((p + 1, 7)),
        4 => Some((p, 0)),
        2 => {
            // A = b (a+ b)*, B = b (a+ b)* a+.
            // A three-state recognizer gives the longest accepted prefix.
            let (mut state, mut value, mut best) = (0, 0, None);
            for (i, &c) in chars.iter().enumerate().skip(p) {
                state = match (state, c) {
                    (0, 'b') | (2, 'b') => 1,
                    (1 | 2, 'a') => 2,
                    _ => break,
                };
                value += if c == 'b' { 10 } else { 1 };
                if (n == 0 && state == 1) || (n == 4 && state == 2) {
                    best = Some((i + 1, value));
                }
            }
            best
        }
        _ => unreachable!(),
    }
}

impl State<MemoDriver> for Observation {
    fn from_driver(d: &MemoDriver) -> Result<Self> {
        Ok(d.obs.clone())
    }
}

impl Driver for MemoDriver {
    type State = Observation;
    fn config() -> Config {
        Config {
            state: &["obs"],
            ..Config::default()
        }
    }
    fn step(&mut self, step: &Step) -> Result {
        switch!(step {
            directInit(f, len, code) => self.init(f,len,code),
            tieInit(f, len, code) => self.init(f,len,code),
            indirectInit(f, len, code) => self.init(f,len,code),
            failedInit(f, len, code) => self.init(f,len,code),
            nullableInit(f, len, code) => self.init(f,len,code),
            extensionInit(f, len, code) => self.init(f,len,code),
            init(f, len, code) => self.init(f,len,code),
            rootRequests(n,p) => { self.pending = Some((n,p)); },
            request(n,p) => { self.pending = Some((n,p)); },
            complete => self.complete(),
            advance => {},
            done => {},
        })
    }
}

#[quint_run(
    spec = "verification/quint/memo.qnt",
    max_samples = 32,
    max_steps = 800,
    seed = "42"
)]
fn generated_requests() -> impl Driver {
    MemoDriver::default()
}

#[quint_run(
    spec = "verification/quint/memo.qnt",
    init = "directInit",
    step = "regressionStep",
    max_samples = 1,
    max_steps = 800,
    seed = "42"
)]
fn generated_direct() -> impl Driver {
    MemoDriver::default()
}

#[quint_run(
    spec = "verification/quint/memo.qnt",
    init = "tieInit",
    step = "regressionStep",
    max_samples = 1,
    max_steps = 800,
    seed = "42"
)]
fn generated_tie() -> impl Driver {
    MemoDriver::default()
}

#[quint_run(
    spec = "verification/quint/memo.qnt",
    init = "indirectInit",
    step = "regressionStep",
    max_samples = 1,
    max_steps = 800,
    seed = "42"
)]
fn generated_indirect() -> impl Driver {
    MemoDriver::default()
}

#[quint_run(
    spec = "verification/quint/memo.qnt",
    init = "failedInit",
    step = "regressionStep",
    max_samples = 1,
    max_steps = 800,
    seed = "42"
)]
fn generated_failed() -> impl Driver {
    MemoDriver::default()
}

#[quint_run(
    spec = "verification/quint/memo.qnt",
    init = "nullableInit",
    step = "regressionStep",
    max_samples = 1,
    max_steps = 800,
    seed = "42"
)]
fn generated_nullable() -> impl Driver {
    MemoDriver::default()
}

#[quint_run(
    spec = "verification/quint/memo.qnt",
    init = "extensionInit",
    step = "regressionStep",
    max_samples = 1,
    max_steps = 800,
    seed = "42"
)]
fn generated_extension() -> impl Driver {
    MemoDriver::default()
}

#[test]
fn independent_fixture_results() {
    // These expected values follow the grammar equations, not a parser run.
    for (f, source, expected) in [
        (0, "aaa", (3, 3)),
        (1, "a", (1, 0)),
        (2, "baab", (4, 22)),
        (4, "", (0, 0)),
        (5, "aaab", (3, 3)),
    ] {
        let ps = parsers(f);
        let mut ctx = Context::new(source);
        assert_eq!(ps[0].parse(0, &mut ctx), Ok(expected), "fixture {f}");
        assert_eq!(
            ps[0].parse(0, &mut ctx),
            Ok(expected),
            "repeated fixture {f}"
        );
    }
    let ps = parsers(3);
    let mut ctx = Context::new("é");
    assert!(ps[0].parse(0, &mut ctx).is_err());
    assert!(ps[0].parse(0, &mut ctx).is_err());
    assert_eq!(ps[2].parse(0, &mut ctx), Ok((1, 7)));
    assert!(
        !ctx.verification_state().1.is_empty(),
        "failed seed schedules persist"
    );
}

#[test]
fn retained_recursion_stack_witness() {
    let ps = parsers(2);
    let mut empty = Context::new("");
    assert!(ps[0].parse(0, &mut empty).is_err());
    assert_eq!(empty.lr_stack, vec![(ps[4].id, 0)]);
    let mut ctx = Context::new("b");
    assert!(ps[4].parse(0, &mut ctx).is_err());
    assert_eq!(ctx.lr_stack, vec![(ps[4].id, 0)]);
    assert!(ps[4].parse(0, &mut ctx).is_err());
    assert_eq!(ctx.lr_stack, vec![(ps[4].id, 0)]);
    assert_eq!(ps[0].parse(0, &mut ctx), Ok((1, 10)));
    assert_eq!(ctx.lr_stack, vec![(ps[4].id, 0), (ps[4].id, 0)]);
}

#[test]
fn exhaustive_fixture_request_pairs() {
    let mut pairs = 0;
    let mut failures = Vec::new();
    for f in 0..6 {
        let ps = parsers(f);
        let roots: &[usize] = match f {
            2 => &[0, 4],
            3 => &[0, 2],
            _ => &[0],
        };
        for len in 0..=4u32 {
            for code in 0..3usize.pow(len) {
                let chars = (0..len)
                    .map(|i| ['a', 'b', 'é'][(code / 3usize.pow(i)) % 3])
                    .collect::<Vec<_>>();
                let requests = roots
                    .iter()
                    .flat_map(|&n| (0..=chars.len()).map(move |p| (n, p)))
                    .collect::<Vec<_>>();
                for &first in &requests {
                    for &second in &requests {
                        let mut ctx = Context::new(chars.iter().collect::<String>());
                        for (n, p) in [first, second] {
                            let actual = ps[n].parse(p, &mut ctx);
                            let expected = reference(f, n, &chars, p);
                            if actual.as_ref().ok().copied() != expected {
                                failures.push(format!("{f}\t{chars:?}\t{first:?}\t{second:?}\t{n},{p}\t{actual:?}\t{expected:?}"));
                            }
                        }
                        pairs += 1;
                    }
                }
            }
        }
    }
    assert_eq!(pairs, 30612);
    println!(
        "Exhaustively enumerated {pairs} retained-context request pairs, 61224 parse requests."
    );
    if let Ok(path) = std::env::var("PACKRUST_TRACE_DIR") {
        let path = std::path::Path::new(&path)
            .parent()
            .unwrap()
            .join("oracle-counterexamples.tsv");
        std::fs::write(path, failures.join("\n")).unwrap();
    }
    assert!(
        failures.is_empty(),
        "{} independent-oracle mismatches; first: {:?}",
        failures.len(),
        failures.first()
    );
}
