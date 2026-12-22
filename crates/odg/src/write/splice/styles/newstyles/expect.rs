/// What the file made must read back as: the style sheets the save added, took out or carried the cells of, and the links of the shapes whose parent it wrote.
#[derive(Debug, Default)]
pub(crate) struct Expect<'a> {
    pub plan: Option<&'a Plan>,
    /// The shapes whose three links name a style sheet the save wrote as their parent: the page's place in the document, the shape's `ID` and the links.
    pub links: Vec<(usize, u32, Links)>,
}

impl Expect<'_> {
        self.plan.is_none_or(Plan::is_empty) && self.links.is_empty()
    }
}

