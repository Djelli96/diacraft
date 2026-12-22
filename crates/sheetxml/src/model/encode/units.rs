/// is written in full and has no name; one that several hold (as one allocation or as equal ones) is written in full once, with the name (`def`), and as a `same` that names
/// it everywhere after, so that what the model holds once, or says in many places alike, the file says once.
#[derive(Default)]
    /// The class of an allocation that is not the first of its class.
    class: HashMap<usize, usize>,
    /// The places that hold each shared class (two or more).
}

impl Units {
    /// The units of `sheets` (a part's own sheets and its shapes' sheets), found by a walk of the shapes with a stack of its own, and the sections of each, in classes of
    /// equal units.
        for s in own {
            classes.place(s);
        }
        classes.shapes(lists);
        Units { class, held, named: HashMap::new(), given: 0, fps: HashMap::new() }
    }

    /// The class of the unit at `addr`: its own address when it is the first of its class, or a unit that was not met.
