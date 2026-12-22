    limits: &Limits,
    work: &mut WriteWork,
    notes: &mut Vec<SaveNote>,
        diff.pages
            .iter()
            .filter(|p| {
                p.any() && matches!((kind, p.source), (PartKind::Content, PageSource::Page(_)) | (PartKind::Styles, PageSource::MasterPage(_)))
            })
            .collect()
    };
    let pages_plan = &diff.pages_plan;
    let plans = &pages_plan.plans;
    for kind in [PartKind::Content, PartKind::Styles] {
        let pages = by_part(kind);
        let background = !pages_plan.back.layout_ops.is_empty();
            continue;
        }
        // The markers of the line ends the first pass named go into `office:styles`, which a document that has none is given first, at its place.
            current = ensure_styles(current, limits, work)?;
        }
        let ctx = PartCtx {
            plans: pages_plan,
            structure: &diff.structure,
            added: &[],
            doc,
            layers: &[],
            layer_flags: &[],
        };
        // A flat document is both parts: the name of the part is no one's here (`Source::Flat` gives the document for any).
    if work.outline_rectangles > 0 {
        notes.insert(0, crate::SaveNote::OutlinesOverBudget { shapes: work.outline_rectangles });
    }
