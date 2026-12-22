use super::*;

#[test]
fn every_window_command_has_a_parameter_doc_the_engine_can_read() {
    for c in UI_COMMANDS {
        param_keys(c.params).unwrap_or_else(|e| panic!("{}: {e}", c.id));
    }
    let mut ids: Vec<_> = UI_COMMANDS.iter().map(|c| c.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), UI_COMMANDS.len(), "an id is listed twice");
}

/// A label being typed is sent before a shape operation changes the drawing, as it is before every command that changes it.
#[test]
fn a_shape_operation_ends_the_text_edit_that_is_open() {
    for op in crate::operations::OPERATIONS {
        assert!(ends_text_edit(crate::operations::command_of(op)), "{}", crate::operations::command_of(op));
    }
    assert!(!ends_text_edit("view.zoomIn"), "zoom leaves the box open");
}

#[test]
fn no_window_command_shares_an_id_with_an_engine_command() {
    for c in UI_COMMANDS {
        assert!(find_command(c.id).is_none(), "{} is in both registries", c.id);
    }
}

/// A command of the window with no parameters says `none` alone, never `none: ...` that reads as a key named `none`.
#[test]
fn every_window_command_that_takes_no_parameters_says_none() {
    for c in UI_COMMANDS {
        let keys = param_keys(c.params).unwrap_or_else(|e| panic!("{}: {e}", c.id));
        if c.params.starts_with("none") || keys.is_empty() {
            assert_eq!(c.params, "none", "{}", c.id);
        }
    }
}

/// `window.languagePreferences` takes no parameters, so a key is refused as it is for every other command with none.
#[test]
fn the_language_preferences_command_refuses_a_key_named_none() {
    let mut app = DiacraftApp::new(diacraft_engine::Session::new(), None);
    for id in ["window.languagePreferences", "window.spelling"] {
        let refused = app.execute(id, &json!({"none": 1})).unwrap_err().to_string();
        assert!(refused.contains("unknown parameter `none`") && refused.contains("takes no parameters"), "{id}: {refused}");
    }
}
