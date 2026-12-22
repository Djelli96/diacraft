    PathSpec { fill: true, segs, no_show: Flag::Off, no_line: Flag::Off }
}

/// A path that only strokes.
    PathSpec { fill: false, segs, no_show: Flag::Off, no_line: Flag::Off }
}

/// A path drawn only while `hidden` is false.
    PathSpec { fill, segs, no_show: Flag::Formula(hidden), no_line: Flag::Off }
}

/// A path that takes the fill and draws no line.
    PathSpec { fill: true, segs, no_show: Flag::Off, no_line: Flag::On }
}

    Seg::Line(fw(x), fh(y))
}

/// A circular or elliptical arc to `to` through `via`, its semi-axes `rx` of the width and `ry` of the height.
    Seg::Half { to: (fw(to.0), fh(to.1)), via: (fw(via.0), fh(via.1)), rx: fw(rx), ry: fh(ry) }
}
