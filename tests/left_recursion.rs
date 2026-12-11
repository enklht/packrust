use packrust::{Context, Parser, char, lazy, satisfy};
use std::{sync::mpsc, thread, time::Duration};

fn bounded(test: impl FnOnce() + Send + 'static) {
    let (done, finished) = mpsc::channel();
    thread::spawn(move || {
        test();
        let _ = done.send(());
    });
    finished
        .recv_timeout(Duration::from_secs(5))
        .expect("recursive parsing must finish within five seconds without panicking");
}

fn expression() -> Parser<u32> {
    lazy("E", |expr| {
        let digit = satisfy("digit", |c| c.is_ascii_digit()).map(|c| c.to_digit(10).unwrap());
        expr.andl(char('+'))
            .and(digit.clone())
            .map(|(left, right)| left + right)
            .or(digit)
    })
}

#[test]
fn direct_recursion_grows_through_the_expression() {
    bounded(|| {
        assert_eq!(
            expression().parse(0, &mut Context::new("1+2+3")),
            Ok((5, 6))
        );
    });
}

#[test]
fn complete_expression_rejects_malformed_or_incomplete_input() {
    bounded(|| {
        let expr = expression().end();
        assert_eq!(expr.run("1+2+3"), Ok(6));
        for source in ["", "+1", "1+", "1++2", "1+2+"] {
            assert!(expr.run(source).is_err(), "accepted {source:?}");
        }
    });
}

#[test]
fn failed_extension_retains_the_longest_result() {
    bounded(|| {
        let repeated = lazy("A", |a: Parser<usize>| {
            a.opt()
                .andl(char('a'))
                .map(|previous| previous.unwrap_or(0) + 1)
        });
        assert_eq!(repeated.parse(0, &mut Context::new("aaab")), Ok((3, 3)));
    });
}

#[test]
fn equal_length_candidate_retains_the_earlier_value() {
    bounded(|| {
        let same_length = lazy("A", |a: Parser<u32>| {
            a.map(|value| value.wrapping_add(1))
                .or(char('a').map(|_| 0))
        });
        assert_eq!(same_length.parse(0, &mut Context::new("a")), Ok((1, 0)));
    });
}

#[test]
fn indirect_recursion_parses_both_sides_of_the_separator() {
    bounded(|| {
        let a = lazy("A", |a| {
            let b = lazy("B", move |b| {
                b.andr(char('a')).or(a.clone().andr(char('a')))
            });
            b.andr(char('b')).or(char('b'))
        });
        let s = a.clone().andl(char('-')).and(a).end();
        assert_eq!(
            s.parse(0, &mut Context::new("baab-baab")),
            Ok((9, ('b', 'b')))
        );
    });
}
