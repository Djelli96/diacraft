}

impl Maps {
    /// The link as the copy has it.
    fn link(&self, link: Option<u32>) -> Option<u32> {
        match link {
            None => None,
            Some(0) => Some(0),
            Some(id) => self.styles.get(&id).copied().flatten(),
        }
    }

        Links { line: self.link(links.line), fill: self.link(links.fill), text: self.link(links.text) }
    }

    /// Whether the copy is the source's: no link and no colour changes.
        !self.recolours && roots.iter().all(|r| self.link(Some(*r)) == Some(*r))
    }
}

