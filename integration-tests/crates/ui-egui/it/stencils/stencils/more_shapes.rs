    // A stencil filed in two folders (Arrow Shapes: Flowchart, and Business > Business Process) has a row in each.
    names.sort();
    names.dedup();
    // A gallery whose masters are all hidden (the legend parts) is offered nowhere; two titles stand in two folders each (Common Icons
    // and Web and Media Icons, Software and Wireframe), and a row is found by its title.
    // The bundled stencils are listed as built in too.
    titles.extend(diacraft_engine::stencil::bundled_rows::rows().iter().map(|row| row.title));
    assert_eq!(names.len(), titles.len(), "a row for every shipped built-in stencil: {names:?}");
    assert!(names.contains(&"shapes.more.Basic Shapes".to_owned()) && names.contains(&"shapes.more.Basic Flowchart".to_owned()));
    w.rest();
    let category = w.state().element("shapes.category.Flowchart").unwrap().rect.center();
    w.rest();
    let flowchart = w.state().element("shapes.more.Basic Flowchart").unwrap().rect.center();
    w.rest();
    assert_eq!(w.state().window_state()["stencil"], "flowchart");
