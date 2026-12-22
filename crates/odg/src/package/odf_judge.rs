}

impl zip::Judge for OdfJudge {
    type Error = ContainerError;

    fn entry(&mut self, entry: &Entry, kept: &[Entry]) -> Result<Verdict, ContainerError> {
        match self.plain.entry(entry, kept)? {
            Verdict::Keep { rename, cap, counted } if !entry.folder && entry.name == MANIFEST_PATH => {
                Ok(Verdict::Keep { rename, cap: cap.min(self.manifest_cap), counted })
            }
            verdict => Ok(verdict),
        }
    }

    fn listed(&mut self, kept: &[Entry], work: &mut Work) -> Result<(), ContainerError> {
        self.plain.listed(kept, work)
    }
}

