    bpmn, c4, chen, cloud, computers, crows_foot, embellishments, network, uml_activity, uml_class, uml_component, uml_sequence, uml_state,
    uml_usecase,
};

/// The families after the first seven stencils, by the stencil id their masters' ids begin with: the second batch's and the Embellishments.
const FAMILIES: [(&str, Table); 14] = [
    ("uml-class", uml_class::keywords),
    ("uml-usecase", uml_usecase::keywords),
    ("uml-sequence", uml_sequence::keywords),
    ("uml-activity", uml_activity::keywords),
    ("uml-state", uml_state::keywords),
    ("uml-component", uml_component::keywords),
    ("bpmn", bpmn::keywords),
    ("c4", c4::keywords),
    ("network", network::keywords),
    ("computers", computers::keywords),
    ("cloud", cloud::keywords),
    ("crows-foot", crows_foot::keywords),
    ("chen", chen::keywords),
    ("embellishments", embellishments::keywords),
];

/// A family's table: the master's id → its search words.
type Table = fn(&str) -> &'static str;

    of_in(&FAMILIES, master_id)
}

/// [`of`] over the families given: an id whose part before the first `.` names one is answered by that family's table, and any other by the first seven stencils' table.
fn of_in(families: &[(&str, Table)], master_id: &str) -> &'static str {
    if let Some((prefix, _)) = master_id.split_once('.')
        && let Some((_, table)) = families.iter().find(|(id, _)| *id == prefix)
    {
        return table(master_id);
    }
    first_seven(master_id)
}

