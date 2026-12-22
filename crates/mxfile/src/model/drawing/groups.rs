
/// What a member's frame needs of its group: its box on the page and its `rotation` in degrees.
#[derive(Debug, Clone, Copy, PartialEq)]
}

/// A point turned about the origin by `degrees` clockwise on the page (y down): the turn draw.io's `rotation` makes.
    if !degrees.is_finite() {
        return p;
    }
    // Exact for the quarter turns that real drawings make, where a sine of 10^-16 would put noise in every pin.
    let (sin, cos) = match degrees.rem_euclid(360.0) {
        0.0 => (0.0, 1.0),
        90.0 => (1.0, 0.0),
        180.0 => (0.0, -1.0),
        270.0 => (-1.0, 0.0),
        d => d.to_radians().sin_cos(),
    };
    Pt { x: p.x * cos - p.y * sin, y: p.x * sin + p.y * cos }
}

/// The pin of a member in its group's frame, in inches: from the group's left side across, and from the group's bottom up, of the member's centre turned back by the
/// group's rotation about the group's centre. With a group that is not turned this is the centre's distance from the left side and the bottom's from the centre's y.
    frame_point(group, member.centre())
}

/// A place of the page (px) in the frame of a group, in inches: from the group's left side across, and from its bottom up, the place turned back by the group's rotation about the
/// group's centre. A connector's ends and the places of its label are measured so.
    let gc = group.rect.centre();
    let back = turn(Pt { x: p.x - gc.x, y: p.y - gc.y }, -group.rotation);
    ((group.rect.width * 0.5 + back.x) / PX_PER_IN, (group.rect.height * 0.5 - back.y) / PX_PER_IN)
}

/// The pin of a shape that is on the page's own layer, in inches: the model's y grows up from the bottom of the page of height `page_height` inches, whose corner (the
/// first tile's) is `origin` in px.
    page_point(origin, page_height, member.centre())
}

/// A place of the page (px) as the model has it, in inches: the pin of a shape's centre, for any place.
    ((p.x - origin.x) / PX_PER_IN, page_height - (p.y - origin.y) / PX_PER_IN)
}

#[cfg(test)]
