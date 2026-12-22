        let outer = std::mem::take(&mut self.keyed);
        let (mut version, mut title) = (Document::CURRENT_VERSION, Self::arc(""));
        self.fields(root, sc, |d, n, v| {
            match n {
                at::VERSION => version = d.u32(&v)?,
                at::TITLE => title = Self::arc(&v),
                _ => return Ok(false),
            }
            Ok(true)
        })?;
        let mut native = self.start_native(sc)?;
        for record in std::mem::replace(&mut self.keyed, outer).entries {
            self.push_kept(&mut native.kept, 0, RawNode::Element(record))?;
        }
            pages: diacraft_doc::SharedVec::new(),
            masters: diacraft_doc::SharedVec::new(),
            stand_ins: diacraft_doc::standin::StandIns::default(),
        })
    }

                    return Err(limit("colour table entries", MAX_COLOR_ENTRIES));
                }
            el::SHEET | el::SAME => {
                // A place holds one sheet: the first, whether it is a `sheet` or a `same` that stands for one; a second is not read and is counted.
                }
            }
            // A document holds one list of comments: the first, and a second is not read and is counted.
            // The lists were read first, by `part_lists`; each is charged here as the element it is.
            el::PAGE_REF | el::MASTER_REF | el::BLOB => {
                // The lists were read by `part_lists` and are charged here as the elements they are. What else is on one is a newer build's, which a
                // record with no slot cannot keep: it is counted.
