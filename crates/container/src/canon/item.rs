
/// A child that is not a keyed element, in the order written: comments are gone and adjacent text is one run.
#[derive(Debug)]
    El(Box<Canon<'a>>),
    Text(Txt<'a>, u64),
    Pi(&'a str, &'a str, u64),
}

impl Item<'_> {
