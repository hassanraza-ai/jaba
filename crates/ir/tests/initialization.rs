use jaba_ir::{Inst::*, *};

fn body(regs: &[Id], params: &[Id], code: Vec<Inst>) -> Body {
    Body {
        regs: regs.to_vec(),
        params: params.to_vec(),
        code: code.into_iter().enumerate().collect(),
        ..Body::default()
    }
}
fn check(types: &[Ty], bodies: Vec<Body>) -> Result<(), (u16, usize)> {
    Program {
        types: types.to_vec(),
        entry: None,
        exports: vec![],
        bodies,
    }
    .verify()
    .map_err(|e| (e.code, e.p))
}
fn single(code: Vec<Inst>) -> Result<(), (u16, usize)> {
    check(&[BOOL, TEXT, TEXT], vec![body(&[0, 1, 2], &[0, 1], code)])
}
#[test]
fn initialization_is_required_on_every_reachable_predecessor() {
    assert_eq!(
        single(vec![
            False(0, 1),
            Set(2, Op::Read(1, false)),
            Label(1),
            Return(2)
        ]),
        Err((9004, 3))
    );
    assert_eq!(
        single(vec![
            False(0, 1),
            Return(1),
            Label(1),
            Set(2, Op::Read(1, true)),
            Return(2)
        ]),
        Ok(())
    );
    assert_eq!(single(vec![False(0, 1), Trap, Label(1), Return(1)]), Ok(()));
    assert_eq!(
        single(vec![False(0, 1), Drop(1), Label(1), Return(1)]),
        Err((9004, 3))
    );
    assert_eq!(single(vec![Drop(2), Drop(2), Return(1)]), Ok(()));
    assert_eq!(single(vec![Label(1), Label(1), Return(1)]), Err((9003, 1)));
    assert_eq!(single(vec![Set(2, Op::Read(1, false))]), Err((9004, 0)));
}
#[test]
fn loop_back_edge_and_reinitialization() {
    for restore in [false, true] {
        let mut code = vec![Label(3), Set(2, Op::Read(1, true)), False(0, 4)];
        if restore {
            code.push(Set(1, Op::Read(2, true)));
        }
        code.extend([Jump(3), Label(4), Return(2)]);
        assert_eq!(single(code), if restore { Ok(()) } else { Err((9004, 1)) });
    }
    assert_eq!(
        single(vec![Set(2, Op::Read(1, true)), Return(1)]),
        Err((9004, 1))
    );
    assert_eq!(single(vec![Set(0, Op::Read(0, true)), Return(0)]), Ok(()));
}
#[test]
fn loans_are_markers_and_not_runtime_values() {
    let loan = || Loan {
        root: 1,
        alias: 2,
        exclusive: false,
    };
    assert_eq!(single(vec![loan(), Through(2), Return(1)]), Ok(()));
    assert_eq!(single(vec![loan(), Return(2)]), Err((9004, 1)));
    assert_eq!(
        single(vec![loan(), Drop(2), Through(2), Return(1)]),
        Err((9004, 2))
    );
    assert_eq!(single(vec![Drop(1), loan(), Return(1)]), Err((9004, 1)));
}
#[test]
fn call_sites_match_arguments_defaults_and_result_types() {
    let call = |arg, result, code| {
        check(
            &[INT, TEXT, INT, TEXT, INT],
            vec![
                body(
                    &[0, 1, 2, 3],
                    &[0, 1],
                    vec![Set(result, Op::Call(1, vec![arg])), Return(result)],
                ),
                body(&[4], &[4], code),
            ],
        )
    };
    assert_eq!(call(Some(0), 2, vec![Return(4)]), Ok(()));
    assert_eq!(call(Some(1), 2, vec![Return(4)]), Err((9003, 0)));
    assert_eq!(call(Some(0), 3, vec![Return(4)]), Err((9003, 0)));
    assert_eq!(call(None, 2, vec![Return(4)]), Err((9003, 0)));
    assert_eq!(
        call(None, 2, vec![Supplied(0, 0), Label(0), Return(4)]),
        Err((9004, 2))
    );
    assert_eq!(
        call(
            None,
            2,
            vec![
                Supplied(0, 0),
                Set(4, Op::Literal(Lit::Int(0))),
                Label(0),
                Return(4)
            ]
        ),
        Ok(())
    );
}
#[test]
fn local_slot_numbers_are_independent_of_global_ids() {
    let regs: Vec<_> = (200..330).collect();
    let mut f = body(
        &regs,
        &[200],
        vec![Set(329, Op::Read(200, false)), Return(329)],
    );
    f.locals.push((329, "last".into()));
    assert_eq!(check(&[INT; 330], vec![f]), Ok(()));
    assert_eq!(
        check(&[INT], vec![body(&[0, 0], &[], vec![Trap])]),
        Err((9003, 0))
    );
    assert_eq!(
        check(&[INT], vec![body(&[0], &[0, 0], vec![Return(0)])]),
        Err((9003, 0))
    );
}

#[test]
fn slot_membership_is_local_and_bounded() {
    let first = body(&[1], &[1], vec![Return(1)]);
    let second = body(&[0], &[0], vec![Return(1)]);
    assert_eq!(check(&[INT, INT], vec![first, second]), Err((9003, 0)));
    assert_eq!(
        check(&[INT], vec![body(&[0], &[0], vec![Return(usize::MAX)])]),
        Err((9003, 0))
    );
    assert_eq!(
        check(&[INT], vec![body(&[usize::MAX], &[], vec![Trap])]),
        Err((9002, 0))
    );
}
