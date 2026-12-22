        let (root, held) = self.parse_part(name, bytes)?;
        let sc = Scope::empty().enter(&root);
            return Ok(None);
        }
        self.notes.report.namespaces.count(sc.ns_of(&root));
