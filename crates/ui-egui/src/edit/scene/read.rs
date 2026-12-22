    let lift = |p: P| place.groups.iter().fold(p, |q, group| group.up(q));
    let (width, height) = (n("Width"), n("Height"));
    let up = |p: P| inches(lift(pose.up(p)), per_inch);
    let corners = [up((0.0, 0.0)), up((width, 0.0)), up((width, height)), up((0.0, height))];
    let low = inches(lift((pose.pin.0 - pose.loc.0, pose.pin.1 - pose.loc.1)), per_inch);
    let frame = (low, (low.0 + width / per_inch, low.1 + height / per_inch));
    let kind = if one_d {
        Kind::Connector
    } else if shape.kind == ShapeType::Group {
        Kind::Group
    } else {
        Kind::Shape
    };
    let ends = one_d.then(|| (inches(lift((n("BeginX"), n("BeginY"))), per_inch), inches(lift((n("EndX"), n("EndY"))), per_inch)));
    let look = Look {
