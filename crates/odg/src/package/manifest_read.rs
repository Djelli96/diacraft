        let (uri, local) = scopes.element(&el.name);
        let in_manifest = uri == Some(MANIFEST);
        if depth == 0 {
    }
    let attr = |name: &str| scopes.attr(el, MANIFEST, name).map(str::to_owned);
    // The attributes besides the name, as written: the media type's place among them is found by its namespace and not by its prefix.
    let is = |key: &str, local: &str| !ns::is_declaration(key) && scopes.attribute(key) == (Some(MANIFEST), local);
    let mut attrs: Vec<(String, String)> = Vec::with_capacity(el.attrs.len());
    let (mut named, mut media_type_at) = (false, None);
    for (key, value) in &el.attrs {
        if !named && is(key, "full-path") {
            named = true;
            continue;
        }
        if media_type_at.is_none() && is(key, "media-type") {
            media_type_at = Some(attrs.len());
        }
        attrs.push((key.clone(), value.clone()));
    }
    if let Some(full_path) = attr("full-path") {
            full_path,
            media_type: attr("media-type"),
            version: attr("version"),
            size: attr("size"),
            encrypted: false,
            attrs,
            media_type_at,
        });
        return Err(OdgError::ManifestMalformed {
            detail: format!("the root is <{}>, not manifest:manifest in the manifest's namespace", root.name),
        });
    }
    for (i, entry) in manifest.entries.iter().enumerate() {
        manifest.index.entry(entry.full_path.clone()).or_insert(i);
    }
