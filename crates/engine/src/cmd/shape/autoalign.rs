//! Auto Align, and Auto Align & Space: the commands behind the last item of Home, Arrange, Align and the second of Position.
//!
use crate::draw::relayout;
use crate::draw::units_per_inch;
use crate::error::Result;

    vec![
        cmd!(
            "shape.autoalign",
            "Auto Align",
            ["Home", "Arrange", "Align"],
            None,
            has_shapes,
            autoalign
        ),
        cmd!(
            "shape.autoalign_space",
            "Auto Align & Space",
            ["Home", "Arrange", "Position"],
            None,
            has_shapes,
            autoalign_space
        ),
    ]
}

/// Lines up the shapes → `{page, shapes, moved, locked, inside_groups}`: `shapes` is 0 for a selection that no connector joins. A call that moves nothing is no undo step.
fn autoalign(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.autoalign";
    let ids = optional_ids(p, ID)?;
    let page = target_page(s, p, ids.as_deref(), ID)?;
    s.edit_if("Auto Align", |doc| {
        let done = relayout::autoalign(doc, page, ids.as_deref()).map_err(|e| e.into_engine(ID))?;
        if !done.changed && done.shapes == 0 && !done.locked.is_empty() {
            return Err(layer_refusal(ID, &done.locked, "lined up"));
        }
        let out = json!({
            "page": page,
            "shapes": done.shapes,
            "moved": done.moved,
            "locked": done.locked,
            "inside_groups": done.inside_groups,
        });
        Ok((out, done.changed))
    })
}

/// Lines up the shapes and spaces them → what `shape.autospace` answers. A call that moves nothing is no undo step.
fn autoalign_space(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.autoalign_space";
    let ids = optional_ids(p, ID)?;
    let page = target_page(s, p, ids.as_deref(), ID)?;
    s.edit_if("Auto Align & Space", |doc| {
        let k = units_per_inch(doc, page);
        let gap = (length(p, "horizontal", ID, k)?, length(p, "vertical", ID, k)?);
        let done = relayout::autoalign_space(doc, page, ids.as_deref(), gap).map_err(|e| e.into_engine(ID))?;
        if !done.changed && done.shapes == 0 && !done.locked.is_empty() {
            return Err(layer_refusal(ID, &done.locked, "lined up and spaced"));
        }
        Ok((spaced_json(page, &done, k), done.changed))
    })
}
