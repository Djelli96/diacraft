        let mut params =
            json!({ "other": self.other, "this_is": if self.newer { "newer" } else { "older" }, "scope": if self.org { "org" } else { "drawing" } });
        if let (Some(path), Some(map)) = (&self.results, params.as_object_mut()) {
            map.insert("results".to_owned(), json!(path));
        }
        params
    }
}

