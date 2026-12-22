
/// What a classifier's own cells say of its layout. Lengths are drawing units; a cell that holds no finite number of its kind reads as none.
#[derive(Clone, Copy, Debug)]
        Rules {
            way: Way::of(lens.user_number(list, "msvSDListDirection")),
            alignment: match lens.user_number(list, "msvSDListAlignment") {
                Some(n) if n == 1.0 || n == 2.0 => n,
                _ => 0.0,
            },
            spacing: length(lens.user_number(list, "msvSDListSpacing")),
            margin: length(lens.user_number(list, "msvSDContainerMargin")),
            header: lens.user_number(list, "HdrHgt").filter(|v| v.is_finite()).map(|v| v.max(0.0)),
        }
    }
}

