use super::*;

#[test]
fn an_engine_error_is_said_as_a_sentence() {
    let e = EngineError::Failed { cmd: "edit.paste".to_owned(), msg: "nothing was pasted: the PNG picture is broken".to_owned() };
    assert_eq!(sentence(&e), "Nothing was pasted: the PNG picture is broken.");
    let e = EngineError::Failed { cmd: "edit.paste".to_owned(), msg: String::new() };
    assert_eq!(sentence(&e), ".");
    let e = EngineError::Disabled { cmd: "x".to_owned(), reason: "Ünïcødé first.".to_owned() };
    assert_eq!(sentence(&e), "Ünïcødé first.");
}
