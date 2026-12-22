            return refuse("a shape read from an element the writer does not write back");
        }
        };
        let kept_body = std::mem::take(&mut self.kept.body);
        let kept_before = std::mem::take(&mut self.kept.before);
        let kept_after = std::mem::take(&mut self.kept.after);
        let alt = std::mem::take(&mut self.kept.alt);
        let native = native::Native {
            alt: Some((alt.0.as_str(), alt.1.as_str())),
            frame: frame_now,
            style: &style_names,
            display: Some(&display),
            geometry: true,
            outline_sections: 1,
            picture: false,
            connector: false,
            route: None,
            glued: [false, false],
            text: &plain,
            text_native,
            picture_bytes: None,
            expected: diacraft_doc::ShapeType::Shape,
        }
        match element {
            // An outline the reader could not read is the file's attributes, which `kept_tag` writes as they were; a view box it did read is written from what it held.
                    .and_then(Result::ok)
                    .ok_or(WriteError::Unsupported("a view box the reader does not read"))?;
        Ok((
            // The children the schema puts before the text first, and a frame's after its content.
            NewWrote { attrs: wrote, paras, tier2: tier2_written, ..NewWrote::default() },
        ))
