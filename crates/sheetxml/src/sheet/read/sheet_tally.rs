/// What reading a sheet has met of its sections so far: the numbers a later section needs from the earlier ones, kept as counters so that a
/// sheet of 8,192 sections is not 8,192 scans of the sections before it (a sheet of 1,024, with 7,500 shapes like it, took 7 seconds).
#[derive(Default)]
pub struct SheetTally {
    /// The bytes charged for what the sheet's children built and the sheet still holds (their cells, and their sections' places in it, net of what was given back for a section
        if section.name == "Geometry" {
            self.geometry += 1;
            self.last_geometry_ix = section.ix;
        } else {
            self.names.insert(section.name.as_str().to_owned());
        }
    }
}
