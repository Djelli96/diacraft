/// What every shape's cells are inherited from, as the scene read it.
#[derive(Clone, Debug)]
    page_sheet: Mark<Sheet>,
    doc_sheet: Mark<Sheet>,
    styles: Mark<Vec<Arc<Vec<Arc<Style>>>>>,
    masters: Mark<Vec<Arc<Vec<Arc<Master>>>>>,
}

impl Inputs {
        Inputs {
            page_sheet: Mark::of(Some(&page.sheet)),
            doc_sheet: Mark::of(Some(&doc.sheet)),
            styles: Mark::of(doc.styles.top_arc()),
            masters: Mark::of(doc.masters.top_arc()),
        }
    }

        self.page_sheet.same(Some(&page.sheet))
            && self.doc_sheet.same(Some(&doc.sheet))
            && self.styles.same(doc.styles.top_arc())
            && self.masters.same(doc.masters.top_arc())
    }
}

