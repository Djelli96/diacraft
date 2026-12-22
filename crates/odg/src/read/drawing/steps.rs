    let mut work = diacraft_container::Work::default();
    // The two trees are parsed one at a time, each when it is converted, so that a read never holds both (`Package::read_deferred`).
    }
    // A file nothing reads that is damaged is left out of the model's parts, and said: a damaged entry does not stop a read.
    let damaged = package.damaged().len();
    if damaged > 0 {
            format!("{damaged} files of the package are damaged and were not kept (the first is \"{first}\"): they are left out of the model and are in the file's bytes as they were")
        });
    }
    if package.part("content.xml").is_none() {
        return Err(OdgError::NoDrawingContent { missing: Missing::ContentPart });
    }
    // DiaCraft's document file is read ahead of the master pages and the pages (a group's data is put on the group as it is built, and a master page is told a background page or a copy of one by it);
    // what else it holds goes over the document after.
        Some(Err(error)) => return Err(error),
        Some(Ok(tree)) => {
            let mut names = names::Names::default();
            let mark = names.enter(&tree);
            if !names.is(&tree, names::Ns::Office, "document-styles") {
                return Err(OdgError::UnexpectedRoot { part: "styles.xml" });
            }
            };
            // The automatic styles of this part that no master page's shape named.
        Some(Ok(tree)) => tree,
        Some(Err(error)) => return Err(error),
        None => return Err(OdgError::NoDrawingContent { missing: Missing::ContentPart }),
    };
    // Both trees are looked through for macros now.
    let mut names = names::Names::default();
    let mark = names.enter(&tree);
    if !names.is(&tree, names::Ns::Office, "document-content") {
        return Err(OdgError::UnexpectedRoot { part: "content.xml" });
    }
    };
    // The automatic styles of this part that no shape, paragraph or run named.
            "DiaCraft's document file holds data for a group that its page does not have by that name (it was renamed or taken away in another program): that data is not read".to_owned()
        });
    }
    // What a page the writer adds reads as its `Layer` rows: it has no layer set of its own, so the document's (a page of the file may have one of its own,
    // which the writer's page-added markup does not). The first page that has none gave it (read and charged); a file whose pages all have one is read for it here.
        Some(rows) => rows,
        None => {
            let mut bare = diacraft_doc::Sheet::default();
            bare.sections.pop()
        }
    };
    // The document file may give a page an `ID` of its own: the index goes by the `ID`s the model has.
    for (at, page) in doc.pages.iter().enumerate() {
        index.set_page_id(at, page.id);
    }
    // The font faces, `meta.xml`, `settings.xml`, the roots, the manifest's rows and the entries nothing else reads (`keep.rs`).
    // (A fill image's picture is one of the definitions' bytes, and no part beside.)
    // The PNG beside each SVG and WebP picture is what shows it; a cache of the drawing and no content.
    for (original, png) in shared.take_stand_ins() {
        doc.stand_ins.insert(original, png, true);
    }
    let mut pictures: HashSet<&str> = shared.picture_entries().collect();
    pictures.extend(fill_entries.iter().map(String::as_str));
