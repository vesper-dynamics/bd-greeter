use bd_greeter::{
    fixture,
    session::{Account, Phase, SessionChoice},
    wire::MessageKind,
};

#[test]
fn login_is_explicit_and_supports_progressive_challenges() {
    let mut session = fixture::connect().unwrap();
    assert!(!session.start());
    assert!(session.begin(Account::Dragon, SessionChoice::Desktop));
    assert!(!session.begin(Account::Visitor, SessionChoice::Console));
    assert!(matches!(
        session.phase(),
        Phase::Challenge {
            kind: MessageKind::Info,
            ..
        }
    ));
    assert!(!session.answer(Some("unexpected")));
    assert!(session.answer(None));
    assert!(matches!(
        session.phase(),
        Phase::Challenge {
            kind: MessageKind::Visible,
            ..
        }
    ));
    assert!(!session.answer(None));
    assert!(session.answer(Some(fixture::VISIBLE_FIXTURE)));
    assert!(matches!(
        session.phase(),
        Phase::Challenge {
            kind: MessageKind::Secret,
            ..
        }
    ));
    assert!(!session.start());
    assert!(session.answer(Some(fixture::SECRET_FIXTURE)));
    assert!(matches!(session.phase(), Phase::Ready));
    assert_eq!(session.selected(), Some(SessionChoice::Desktop));
    assert!(session.start());
    assert!(matches!(session.phase(), Phase::Started));
    assert!(!session.start());
    assert!(!session.cancel());
}

#[test]
fn rejection_informational_error_and_cancel() {
    let mut session = fixture::connect().unwrap();
    assert!(session.begin(Account::Visitor, SessionChoice::Console));
    assert!(session.cancel());
    assert!(matches!(session.phase(), Phase::Idle));
    assert_eq!(session.selected(), None);
    assert!(session.begin(Account::Visitor, SessionChoice::Console));
    assert!(session.answer(None));
    assert!(session.answer(Some(fixture::VISIBLE_FIXTURE)));
    assert!(session.answer(Some(fixture::SECRET_FIXTURE)));
    assert!(matches!(
        session.phase(),
        Phase::Challenge {
            kind: MessageKind::Error,
            ..
        }
    ));
    assert!(session.answer(None));
    assert!(matches!(session.phase(), Phase::Rejected));
    assert!(!session.start());
}

#[test]
fn unexpected_answers_rejected_and_ready_state_can_be_cancelled() {
    let mut session = fixture::connect().unwrap();
    assert!(session.begin(Account::Dragon, SessionChoice::Console));
    assert!(session.answer(None));
    assert!(!session.answer(Some(&"a".repeat(4097))));
    assert!(session.answer(Some("wrong fixture")));
    assert!(matches!(session.phase(), Phase::Rejected));
    let mut session = fixture::connect().unwrap();
    assert!(session.begin(Account::Dragon, SessionChoice::Console));
    assert!(session.answer(None));
    assert!(session.answer(Some(fixture::VISIBLE_FIXTURE)));
    assert!(session.answer(Some(fixture::SECRET_FIXTURE)));
    assert!(session.cancel());
    assert!(!session.start());
    assert!(matches!(session.phase(), Phase::Idle));
}
