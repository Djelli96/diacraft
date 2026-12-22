            tainted: false,
            stand_in: false,
            must_fail: false,
            no_shadow: false,
            v => (v.clone(), None, None),
        };
        CellEval {
            kind: CellKind::Formula,
