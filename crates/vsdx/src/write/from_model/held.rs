
// ----------------------------------------------------------------------------------------------------------------- what is written

/// What a part is made from.
#[derive(Clone, Copy)]
    Document,
    Pages,
    Masters,
    Windows,
    Comments,
    Validation,
    Core,
    App,
    Custom,
    SolutionsIndex,
    Solution,
    /// The solution part of the shape data sets (`shape_data_sets.rs`).
    ShapeDataSets,
    Theme(&'a Arc<Theme>),
    Page(usize),
    Master(usize),
    Media(usize),
    Held(&'a Arc<Part>),
    /// A byte string that the data of the other format rides with, in a part of DiaCraft's own (`carry.rs`): the number of the blob in [`Book::carried`].
    Blob(usize),
    /// An object an `.odg` frame carried back, written as an embedding (`objects.rs`): its number in [`Book::embedded`].
    Object(usize),
    /// A data part (`data_sets.rs`), made as it was planned: its number in [`Book::data_bodies`].
    Data(usize),
}
// ----------------------------------------------------------------------------------------------------------------- the items

/// What the writer needs of a page or a master to place it.
    fn id(&self) -> u32;
    fn rel_id(&self) -> Option<&'a str>;
    fn part_name(&self) -> Option<&'a str>;
    fn content(&self) -> Content<'a>;
    fn ct(&self) -> &'static str;
    fn body(&self) -> Body<'a>;
    /// Whether the item has a part of its own in the file written: it had one, or has content, or is a page of a drawing (a stencil's pages have none).
    fn needs_part(&self, drawing: bool) -> bool;
    /// Whether the item is a background page.
    fn background(&self) -> bool {
        false
    }
}

    let doc = kept.as_ref().map_or(doc, |k| &k.doc);
    // A page given a new name is a change of the content: the bookkeeping of an unedited visit (the program's name, the thumbnail) is not kept for it.
    let edited_options;
    let options = if kept.is_some() && options.content_unchanged {
        edited_options = WriteOptions { content_unchanged: false, ..options.clone() };
        &edited_options
    } else {
        options
    };
    let mut book = Book::new(doc, options);
