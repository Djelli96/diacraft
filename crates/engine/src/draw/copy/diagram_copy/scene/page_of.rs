        let mut glue: HashMap<u32, Vec<Connect>> = HashMap::new();
        for connect in page.connects.iter() {
            glue.entry(connect.from_sheet).or_default().push(Connect::clone(connect));
        }
        let scale = pages::sheet(reader, page.id).scale;
        Ok(PageOf { page, scale, behind, layers: read_layers(reader.doc(), page.id)?, refs: shape_refs(page), glue })
    }
}

