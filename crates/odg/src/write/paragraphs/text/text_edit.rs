/// What a text edit changes: the paragraphs the file holds as the baseline model has them (`old`), the paragraphs of the model (`new`), and the plan that
/// makes the one the other. The characters of a paragraph that is kept are let go.
#[derive(Clone, Debug)]
pub(crate) struct TextEdit {
    pub old: Vec<View>,
    pub new: Vec<View>,
    pub steps: Vec<Step>,
}

impl TextEdit {
    /// The paragraphs the save writes, as the model has them: the place each has in the text after the save and what it reads as.
    pub(crate) fn written(&self) -> Vec<(usize, String)> {
        self.steps
            .iter()
            .filter_map(|s| match *s {
                Step::Edit { new, .. } | Step::Insert { new } => self.new.get(new).map(|v| (new, v.chars.clone())),
                _ => None,
            })
            .collect()
    }

    /// Whether any paragraph the save writes holds a character: a custom shape that holds text has its frame held (`draw:auto-grow-height`).
    pub(crate) fn holds_text(&self) -> bool {
        self.steps.iter().any(|s| match *s {
            Step::Edit { new, .. } | Step::Insert { new } => self.new.get(new).is_some_and(|v| !v.chars.is_empty()),
            _ => false,
        })
    }
}

    // is no format a person sees (the engine leaves one after the characters of a formatted run are deleted), and is not refused.
    let all_kept = plan.iter().all(|s| matches!(s, Step::Keep { .. }));
    let was = runs::row_keys(&old.sheet, steps);
    let mut now = runs::row_keys(&new.sheet, steps);
    now.retain(|k| !was.contains(k));
    // Rows that ride whole in DiaCraft's data (`rows_ride`): a row no character uses is kept there, and is no loss.
    if !now.is_empty() && !rows_ride {
        if all_kept {
            return Err(WORDS_UNUSED_ROW);
        }
        // A row a character of the new text has is used; what is left holds no character.
            // One for the paragraph, and one for each of its runs.
            *steps = steps.saturating_add(1).saturating_add(v.runs.len() as u64);
            if let Some(p) = &v.pp {
                now.remove(&(true, p.key.clone()));
            }
            for r in &v.runs {
                if let Some(p) = &r.props {
                    now.remove(&(false, p.key.clone()));
                }
            }
        }
