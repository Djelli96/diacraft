        match name {
            at::ID => self.id = d.u32(value)?,
            at::NAME => self.name = Some(Arc::from(value)),
            at::NAME_U => self.name_u = Some(Arc::from(value)),
            at::TYPE => {
                self.kind = match value {
                    "Shape" => ShapeType::Shape,
                    "Group" => ShapeType::Group,
                    "Foreign" => ShapeType::Foreign,
                    "Guide" => ShapeType::Guide,
                    _ => return Err(d.bad("a shape type the vocabulary does not list")),
                }
            }
            at::TYPE_OTHER => self.kind = ShapeType::Other(Arc::from(value)),
            at::MASTER => self.master = Some(d.u32(value)?),
            at::MASTER_SHAPE => self.master_shape = Some(d.u32(value)?),
            at::DEL => self.del = d.flag(value)?,
            at::DATA1 => self.data1 = Some(Arc::from(value)),
            at::DATA2 => self.data2 = Some(Arc::from(value)),
            at::DATA3 => self.data3 = Some(Arc::from(value)),
            _ => return Ok(false),
        }
        Ok(true)
    }
}

impl Default for ShapeFields {
    fn default() -> ShapeFields {
        ShapeFields {
            id: 0,
            name: None,
            name_u: None,
            kind: ShapeType::Unspecified,
            master: None,
            master_shape: None,
            del: false,
            data1: None,
            data2: None,
            data3: None,
        }
    }
}

