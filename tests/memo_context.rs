use packrust::{Context, Parser, char, lazy};
use std::{cell::RefCell, rc::Rc};

// A = b (a+ b)* and B = b (a+ b)* a+.
fn indirect_roots() -> (Parser<i64>, Parser<i64>) {
    let slot = Rc::new(RefCell::new(None));
    let capture = slot.clone();
    let a = lazy("A", move |a: Parser<i64>| {
        let b = lazy("B", move |b: Parser<i64>| {
            b.and(char('a'))
                .map(|(v, _)| v + 1)
                .or(a.clone().and(char('a')).map(|(v, _)| v + 1))
        });
        *capture.borrow_mut() = Some(b.clone());
        b.and(char('b'))
            .map(|(v, _)| v + 10)
            .or(char('b').map(|_| 10))
    });
    let b = slot.borrow().as_ref().unwrap().clone();
    (a, b)
}

#[test]
fn cached_dependent_matches_fresh_parse() {
    let (a, b) = indirect_roots();
    // Independent grammar expectations: A accepts "bab", B accepts its "ba" prefix.
    assert_eq!(a.parse(0, &mut Context::new("bab")), Ok((3, 21)));
    assert_eq!(b.parse(0, &mut Context::new("bab")), Ok((2, 11)));
    let mut retained = Context::new("bab");
    assert_eq!(a.parse(0, &mut retained), Ok((3, 21)));
    assert_eq!(b.parse(0, &mut retained), Ok((2, 11)));
}

#[test]
fn cached_shorter_dependent_matches_fresh_parse() {
    let (a, b) = indirect_roots();
    assert_eq!(b.parse(0, &mut Context::new("baba")), Ok((4, 22)));
    assert_eq!(a.parse(0, &mut Context::new("baba")), Ok((3, 21)));
    let mut retained = Context::new("baba");
    assert_eq!(b.parse(0, &mut retained), Ok((4, 22)));
    assert_eq!(a.parse(0, &mut retained), Ok((3, 21)));
    assert_eq!(b.parse(0, &mut retained), Ok((4, 22)));
    assert_eq!(a.parse(0, &mut retained), Ok((3, 21)));
}

#[test]
fn failed_extension_does_not_restore_a_failed_dependent_seed() {
    let (a, b) = indirect_roots();
    let mut retained = Context::new("ba");
    assert_eq!(a.parse(0, &mut retained), Ok((1, 10)));
    assert_eq!(b.parse(0, &mut retained), Ok((2, 11)));
    assert_eq!(a.parse(0, &mut retained), Ok((1, 10)));
}
