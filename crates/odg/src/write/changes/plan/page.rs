            for plan in &faces {
                if let FacePlan::Out(face) = plan
                    && let Some(slot) = gone.get_mut(*face as usize)
                {
                    *slot = true;
                }
            }
            gone
        }
    };
            return Err(WriteError::Unsupported(WORDS_POLY_GLUE));
        }
    }
    ed.onto_targets.clear();
    if diff.shapes.iter().any(|c| c.tier2.as_ref().is_some_and(|t| !t.onto.is_empty())) {
        ed.onto_targets = ed.connector_targets(diff)?;
    }
    for edit in diff.glue.iter().filter(|e| e.to.is_none()) {
        let (ord, start) = (edit.ord, edit.start);
        // A segment the file holds as a polyline has no glue in its element: DiaCraft's data carries it, and the edit of that took the end out (`Tier2Edit::unglued`). An end that no edit of
        // the shape's data took out would leave the glue in the file, and is refused in words.
        if matches!(shape.kind, Kind::Polyline | Kind::Path) {
            let taken = diff.shapes.iter().any(|c| c.ord == ord && c.tier2.as_ref().is_some_and(|t| t.unglued[usize::from(!start)]));
            if !taken {
                return Err(WriteError::Unsupported(WORDS_POLY_GLUE));
            }
            continue;
        }
        ed.unglue(shape, start)?;
    }
        ed.notes.push(crate::SaveNote::GroupFrameNotKept { page: diff.page_at, shape: group, glued, glued_total });
    }
