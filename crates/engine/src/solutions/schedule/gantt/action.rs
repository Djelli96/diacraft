
// ---- what the commands change ------------------------------------------------------------------------------------------------------

/// What a task command does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
    Link,
    Unlink,
    Outdent,
    Indent,
    New,
    Delete,
    ScrollToTask,
    ScrollToStart,
    ScrollToFinish,
    ScrollLeft,
    ScrollRight,
}

impl Action {
        ("link", Action::Link),
        ("unlink", Action::Unlink),
        ("outdent", Action::Outdent),
        ("indent", Action::Indent),
        ("new", Action::New),
        ("delete", Action::Delete),
        ("scroll_to_task", Action::ScrollToTask),
        ("scroll_to_start", Action::ScrollToStart),
        ("scroll_to_finish", Action::ScrollToFinish),
        ("scroll_left", Action::ScrollLeft),
        ("scroll_right", Action::ScrollRight),
    ];

