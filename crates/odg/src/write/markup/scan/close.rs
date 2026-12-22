                page.close_start = close_start;
                page.end = end;
                page.empty = empty;
            }
        }
        Role::Shape(_) => {
                && let Some(shape) = page.shapes.get_mut((frame.shape as usize).saturating_sub(1))
            {
                shape.close_start = close_start;
                shape.end = end;
            {
                last.1 = end;
            }
        }
        // The page's first layer set is closed: a later one's layers are no rows of the page.
        Role::PageLayerSet => {
                (common.close_start, common.end, common.empty) = (close_start, end, empty);
            }
        }
        // The first of each, whose start tag the scan noted: a later one closing leaves it alone.
        Role::MasterStyles => {
                (held.close_start, held.end, held.empty) = (close_start, end, empty);
            }
        }
        Role::LayerSet => {
                (held.close_start, held.end, held.empty) = (close_start, end, empty);
            }
        }
                (fonts.close_start, fonts.end, fonts.empty) = (close_start, end, empty);
            }
        }
        Role::AutoStyles => {
                auto.close_start = close_start;
                auto.end = end;
                auto.empty = empty;
            }
        }
        Role::Style => {
                (def.close_start, def.end, def.empty) = (close_start, end, empty);
            }
        }
        Role::Layout => {
        Some(Kid::Geometry { empty: e, end: en, .. }) => (*e, *en) = (empty, end),
        Some(Kid::Para { empty: e, close_start: cs, end: en, .. }) => (*e, *cs, *en) = (empty, close_start, end),
        Some(Kid::Item { end: en, .. } | Kid::List { end: en, .. } | Kid::Break { end: en, .. } | Kid::Glue { end: en, .. }) => *en = end,
        Some(Kid::Child { close_start: cs, end: en, .. }) => (*cs, *en) = (close_start, end),
        Some(Kid::Alt { plain, end: en, content, .. }) => {
            *en = end;
            content.1 = close_start;
            // An element written empty has no text, and is no row.
            *plain &= !empty;
        }
        None => {}
    }
}
