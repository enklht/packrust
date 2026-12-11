use packrust::{Context, Parser, char, keyword, lazy, satisfy};

#[test]
fn character_mismatch_and_eof_keep_their_reasons() {
    assert_eq!(
        char('a').run("b").unwrap_err().to_string(),
        "b\n^\nexpected 'a' got b\n"
    );
    assert_eq!(
        char('a').run("").unwrap_err().to_string(),
        "\n^\nexpected 'a' got EOF\n"
    );
    assert_eq!(
        satisfy("digit", |c| c.is_ascii_digit())
            .run("x")
            .unwrap_err()
            .to_string(),
        "x\n^\nexpected digit got x\n"
    );
}

#[test]
fn keyword_mismatch_keeps_an_empty_reason_at_its_start() {
    for source in ["inx", "in", ""] {
        assert_eq!(
            keyword("int").run(source).unwrap_err().to_string(),
            format!("{source}\n^\n\n")
        );
    }
    assert_eq!(
        char('é')
            .andr(keyword("int"))
            .run("éinx")
            .unwrap_err()
            .to_string(),
        "éinx\n ^\n\n"
    );
}

#[test]
fn try_map_reports_the_position_after_consumption() {
    let parser = keyword("é猫").try_map(|_| None::<char>);
    assert_eq!(
        parser.run("é猫!").unwrap_err().to_string(),
        "é猫!\n  ^\ntry map failed: got None\n"
    );
}

#[test]
fn end_reports_the_first_trailing_character() {
    assert_eq!(
        keyword("é猫")
            .end()
            .run("é猫!tail")
            .unwrap_err()
            .to_string(),
        "é猫!tail\n  ^\nexpected EOF found !\n"
    );
    assert_eq!(keyword("é猫").end().run("é猫"), Ok("é猫".to_string()));
}

#[test]
fn parse_positions_count_characters_instead_of_bytes() {
    assert_eq!(
        char('a')
            .parse(2, &mut Context::new("é猫x"))
            .unwrap_err()
            .to_string(),
        "é猫x\n  ^\nexpected 'a' got x\n"
    );
    assert_eq!(
        char('a')
            .parse(3, &mut Context::new("é猫x"))
            .unwrap_err()
            .to_string(),
        "é猫x\n   ^\nexpected 'a' got EOF\n"
    );
}

#[test]
fn alternatives_choose_the_farther_error_from_either_side() {
    let near = char('x');
    let far = char('é').andr(char('a'));
    let expected = far.run("é!").unwrap_err();
    assert_eq!(expected.to_string(), "é!\n ^\nexpected 'a' got !\n");
    assert_eq!(
        near.clone().or(far.clone()).run("é!"),
        Err(expected.clone())
    );
    assert_eq!(far.or(near).run("é!"), Err(expected));
}

#[test]
fn alternatives_keep_the_left_error_on_ties() {
    let a = char('é').andr(char('a'));
    let b = char('é').andr(char('b'));
    let error_a = a.run("é!").unwrap_err();
    let error_b = b.run("é!").unwrap_err();
    assert_eq!(error_a.to_string(), "é!\n ^\nexpected 'a' got !\n");
    assert_eq!(error_b.to_string(), "é!\n ^\nexpected 'b' got !\n");
    assert_eq!(a.clone().or(b.clone()).run("é!"), Err(error_a));
    assert_eq!(b.or(a).run("é!"), Err(error_b));
}

#[test]
fn unresolved_left_recursion_keeps_its_diagnostic() {
    let recursive = lazy("recursive", |parser: Parser<char>| parser);
    assert_eq!(
        recursive
            .parse(1, &mut Context::new("é!"))
            .unwrap_err()
            .to_string(),
        "é!\n ^\nfailed to resolve left recursion\n"
    );
}
