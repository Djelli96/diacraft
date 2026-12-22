    };
}

/// Every preset we generate, in gallery order.
pub static CATALOG: &[PresetInfo] = &[

pub fn info(name: &str) -> Option<&'static PresetInfo> {
    CATALOG.iter().find(|p| p.name == name)
}

