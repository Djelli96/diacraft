/// What a part takes in the file beside its own bytes, at most: its two headers, each with its name.
const PART_OVERHEAD: usize = 512;
        let mut parts = Self { package: PackageWriter::new(content_types.as_bytes())?, left: most };
        parts.charge(content_types.len())?;
        Ok(parts)
    }

        self.charge(bytes.len())?;
        Ok(self.package.add(name, bytes)?)
    }
    fn charge(&mut self, bytes: usize) -> Result<(), Error> {
        self.left = self.left.checked_sub(bytes.saturating_add(PART_OVERHEAD)).ok_or(Error::TooLarge)?;
        Ok(())
    }
