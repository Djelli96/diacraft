
/// The `Width` and `Height` of the shape, where they are lengths above 0: what an arc, and a coordinate that is its value, are worked out in.
#[derive(Clone, Copy)]
        let get = |name: &str| sheet.cell(name).and_then(|c| c.value.as_ref()?.number()).filter(|v| v.is_finite() && *v > 0.0);
        Size { w: get("Width"), h: get("Height"), by_value: false, page: None }
    }

