/// A length that follows the page: `w` times its width, plus `h` times its height, plus `u` logical units.
#[derive(Clone, Copy, Debug, PartialEq)]
        Len::new(self.w * k, self.h * k, self.u * k)
    }

    /// The length on a page `(width, height)`, in drawing units.
        self.w * page.0 + self.h * page.1 + self.u * unit_of(page)
    }

    /// The length as a formula of the page's cells with the value it gives on `page`, in inches.
        let terms = [(self.w, "ThePage!PageWidth"), (self.h, "ThePage!PageHeight"), (self.u, UNIT)];
        formula_cell(&terms, self.value(page)).with_unit("IN")
    }
}

