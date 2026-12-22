/// The templates that have a picture, with their PNGs, in the order of the recipes.
pub fn all() -> impl Iterator<Item = (&'static str, &'static [u8])> {
    table::PREVIEWS.iter().map(|(template, _, png)| (*template, *png))
}

