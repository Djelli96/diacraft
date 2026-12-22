        crate::work::carry_part_read(1);
        self.notes.report.carry.parts_seen = self.notes.report.carry.parts_seen.saturating_add(1);
        if skip.contains(&record.id.0) {
        }
        if named.get(record.path.as_str()).copied().unwrap_or(0) > 1 {
        }
        let Some(row) = parts.by_id.get(record.path.as_str()) else {
        };
        let Some(bytes) = row.target.as_deref().and_then(|target| self.bytes_of(target)) else {
        };
        // What the record says it is: the size first, which costs nothing; the stamp of the bytes is the codec's to check as it takes them.
        if u64::try_from(bytes.len()).ok() != Some(record.size) {
        }
        let copy = match parts.copies.get(&record.path) {
            Some(copy) => copy.clone(),
            None => {
                // Charged first, as every byte the model keeps is.
                let made = if self.take_exact(arc_str(bytes.len())).is_ok() {
                    crate::work::carry_blob_bytes(bytes.len());
                    Some(Arc::<[u8]>::from(bytes))
                } else {
                    None
                };
                parts.copies.insert(record.path.clone(), made.clone());
                made
            }
        };
        if let Some(copy) = copy
            && stamp_of_bytes(&copy) == record.stamp
        {
        if macro_skipped > 0 {
            self.notes.warn("diacraft_macro_refused", || {
                format!("{macro_skipped} parts of a macro project that DiaCraft's part carries are left out: the type of the file allows no macros")
            });
        }
        if missing > 0 {
            self.notes.warn("diacraft_part_missing", || {
                format!("{missing} parts that DiaCraft's part names are not in the file, or are not what the item says, and are left out")
            });
        }
        if twice > 0 {
            self.notes.warn("diacraft_part_twice", || {
                format!("{twice} parts that DiaCraft's part carries are named by more than one record of one item, and are left out")
            });
        }
        if unaffordable > 0 {
            self.notes.warn("diacraft_items_not_read", || {
                format!("{unaffordable} parts that DiaCraft's part carries are left out: the memory a read may hold is spent")
            });
        }
    let (mut of_macros, mut of_others): (HashSet<u32>, HashSet<u32>) = (HashSet::new(), HashSet::new());
    for part in fragment.children_named("part") {
        let Some(blob) = part.attr("blob").and_then(|v| v.parse::<u32>().ok()) else { continue };
