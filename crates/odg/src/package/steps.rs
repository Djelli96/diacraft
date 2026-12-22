
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_container::Work;
    let rows = archive.rows();
    let mut index = HashMap::with_capacity(archive.entries().len());
    for (i, entry) in archive.entries().iter().enumerate() {
        index.entry(entry.name.clone()).or_insert(i);
    }
    let entries = archive.into_entries();
    let damaged: Vec<String> = kept.damaged.iter().filter_map(|&i| entries.get(i)).map(|e| e.name.clone()).collect();
    let parts: Vec<Part> = entries
        .into_iter()
        .zip(data)
        .map(|(entry, data)| Part { inflated: data.is_some() || entry.folder, entry, data: Arc::from(data.unwrap_or_default()) })
        .collect();
    for (capped, more) in [(incomplete, Kind::Incomplete), (missing, Kind::Missing)] {
        warnings.extend(capped.named);
        if capped.more > 0 {
            warnings.push(match more {
                Kind::Incomplete => Warning::MoreManifestIncomplete { count: capped.more },
                Kind::Missing => Warning::MoreManifestListsMissingFile { count: capped.more },
            });
        }
    }
    let mut seen: HashSet<&str> = HashSet::new();
    let mut duplicates = Capped::new(limits.max_report_entries);
    for entry in &manifest.entries {
        if !seen.insert(entry.full_path.as_str()) {
            duplicates.push(|| Warning::ManifestDuplicateEntry { path: entry.full_path.clone() });
        }
    }
    warnings.extend(duplicates.named);
    if duplicates.more > 0 {
        warnings.push(Warning::MoreManifestDuplicateEntries { count: duplicates.more });
    }
    let files = || parts.iter().filter(|p| !p.entry.folder).map(|p| p.entry.name.as_str());
    let signed = files().any(|name| name.strip_prefix("META-INF/").is_some_and(|rest| rest.contains("signatures")));
    let mut kept_trees = Vec::new();
    if trees {
        let mut parsed = 0u64;
        for name in TREE_PARTS {
            let Some(part) = index.get(name).and_then(|&i| parts.get(i)).filter(|p| !p.entry.folder) else { continue };
            parsed = parsed.saturating_add(part.data.len() as u64);
            if parsed > limits.max_xml_bytes {
                return Err(OdgError::Limit { kind: LimitKind::XmlBytes, max: limits.max_xml_bytes });
            }
            let tree = xml::parse_counted(&part.data, &limits.container.xml, work);
            match &tree {
                Err(error) => warnings.push(Warning::PartNotScanned { part: name.to_owned(), class: error.class() }),
            }
            kept_trees.push((name, tree));
        }
    }
