use super::*;

/// The clipboard's keys as the window system gives them: Ctrl+V, or Command+V on a Mac, is a paste; with Alt (Paste Special off a Mac) or Shift (Paste
/// Special on a Mac, `shortcuts.rs`) it is not.
#[test]
fn a_paste_key_is_the_command_key_and_v_alone() {
    let none = Modifiers::NONE;
    let ctrl = Modifiers { ctrl: true, command: true, ..none };
    let cmd = Modifiers { mac_cmd: true, command: true, ..none };
    for os in [OperatingSystem::Windows, OperatingSystem::Nix] {
        assert!(matches!(clipboard_key(Key::V, ctrl, os), Some(Asked::Paste)), "{os:?}");
        assert!(clipboard_key(Key::V, Modifiers { alt: true, ..ctrl }, os).is_none(), "{os:?}: Ctrl+Alt+V is Paste Special");
        assert!(clipboard_key(Key::V, Modifiers { shift: true, ..ctrl }, os).is_none(), "{os:?}");
    }
    let mac = OperatingSystem::Mac;
    assert!(matches!(clipboard_key(Key::V, cmd, mac), Some(Asked::Paste)));
    assert!(clipboard_key(Key::V, Modifiers { shift: true, ..cmd }, mac).is_none(), "Shift+Command+V is Paste Special");
    assert!(clipboard_key(Key::V, Modifiers { alt: true, ..cmd }, mac).is_none());
    assert!(matches!(clipboard_key(Key::C, cmd, mac), Some(Asked::Copy)));
}

/// On a Mac, Control+Command+V is the Mac's key to apply formatting to the selection: the raw path
/// must not paste on it, nor copy or cut on Control+Command+C and Control+Command+X. Command+V still pastes, Shift+Command+V
/// is Paste Special's, and off a Mac Control is the command key itself, so Ctrl+V and Ctrl+Alt+V keep their meaning.
#[test]
fn control_command_is_not_a_clipboard_key_on_a_mac() {
    let none = Modifiers::NONE;
    let mac = OperatingSystem::Mac;
    let ctrl_cmd = Modifiers { ctrl: true, mac_cmd: true, command: true, ..none };
    assert!(clipboard_key(Key::V, ctrl_cmd, mac).is_none(), "Control+Command+V applies formatting on a Mac");
    assert!(clipboard_key(Key::C, ctrl_cmd, mac).is_none(), "Control+Command+C copies the formatting on a Mac");
    assert!(clipboard_key(Key::X, ctrl_cmd, mac).is_none());
    let cmd = Modifiers { mac_cmd: true, command: true, ..none };
    assert!(matches!(clipboard_key(Key::V, cmd, mac), Some(Asked::Paste)));
    assert!(clipboard_key(Key::V, Modifiers { shift: true, ..cmd }, mac).is_none(), "Shift+Command+V is Paste Special");
    assert!(clipboard_key(Key::V, Modifiers { alt: true, ..cmd }, mac).is_none());
    for os in [OperatingSystem::Windows, OperatingSystem::Nix] {
        let ctrl = Modifiers { ctrl: true, command: true, ..none };
        assert!(matches!(clipboard_key(Key::V, ctrl, os), Some(Asked::Paste)), "{os:?}");
        assert!(clipboard_key(Key::V, Modifiers { alt: true, ..ctrl }, os).is_none(), "{os:?}: Ctrl+Alt+V is Paste Special");
    }
}
