/// The data of the page, read and checked.
#[derive(Debug, Clone, PartialEq, Eq)]
impl Comparison {
    /// How many rows each column has with each value: (Full, Partial, Not yet, unknown), for the reference app, draw.io, LibreOffice and DiaCraft.
        let mut counts = [[0; 4]; 4];
        let slot = |value: Value| match value {
            Value::Full => 0,
            Value::Partial => 1,
            Value::NotYet => 2,
            Value::Unknown => 3,
        };
        for row in &self.rows {
            for (column, value) in [row.reference.value, row.drawio.value, row.libreoffice.value, row.diacraft.value()].into_iter().enumerate() {
                if let Some(count) = counts.get_mut(column).and_then(|c| c.get_mut(slot(value))) {
                    *count += 1;
                }
            }
        }
        counts
    }

    /// The line `cargo xtask site` prints for the page.
        let [_, _, _, us] = self.counts();
        format!(
            "site: feature comparison: {} rows in {} areas, {} features only DiaCraft has; DiaCraft is Full in {}, Partial in {} and Not yet in {}",
            self.rows.len(),
            self.areas.len(),
            self.only.len(),
            us[0],
            us[1],
            us[2]
        )
    }
}

