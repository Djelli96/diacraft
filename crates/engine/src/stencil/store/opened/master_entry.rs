/// One master of an opened stencil, as a listing has it.
#[derive(Clone, Debug)]
pub struct MasterEntry {
    /// Where the master is in the stencil's model (`Document::masters`).
    /// The master's `ID`. The first master with an `ID` is the one that has an entry; a hostile file's second one cannot be told from it.
    pub id: u32,
    /// Whether the master's shape is a part of a structure: typed `Container` or `List` by its `User.msvStructureType`. The AutoConnect strip does
    /// not offer it, and AutoConnect does not join it.
        let mut v = json!({
            "id": self.id.to_string(),
            "name": self.name,
            "width": self.width,
            "height": self.height,
            "connection_points": self.connection_points,
            "one_d": self.one_d,
            "hidden": self.hidden,
            "icon": match self.icon {
                IconState::Listed(info) => json!({ "format": info.format.word(), "bytes": info.bytes }),
                IconState::None | IconState::Refused(_) => Value::Null,
            },
        });
        if let (IconState::Refused(problem), Some(map)) = (self.icon, v.as_object_mut()) {
            map.insert("icon_refused".to_owned(), json!(problem.words()));
        }
        if let (true, Some(map)) = (self.part, v.as_object_mut()) {
            map.insert("part".to_owned(), json!(true));
            if !self.one_d {
                map.insert("autoconnect".to_owned(), json!(false));
            }
        }
        v
    }
}

