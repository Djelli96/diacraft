/// The picture a position holds, if any: its width over its height, whether it is hidden, and whether its `frame` member holds it (the group form), whose
/// box is the member's own and which writes no text block.
#[derive(Clone, Copy)]
        let (holder, on_frame) = match org_picture::holder(doc, at) {
            org_picture::Holder::Own(own) => (own, false),
            org_picture::Holder::Frame { frame, .. } => (frame, true),
            org_picture::Holder::None => return None,
        };
        let foreign = doc.shape(&holder)?.foreign.as_ref().filter(|f| f.picture.is_some())?;
        Some(Held { aspect: org_picture::aspect_of(foreign), hidden: org_picture::state(doc, at).hidden, on_frame })
    }
}

