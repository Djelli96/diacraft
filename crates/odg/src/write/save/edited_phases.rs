        let Saving { doc, diff, options, version, cost, retype, copies } = saving;
        let limits = &options.limits;
        // (A background page the model added has no element among the pages: its master page is the plan's.)
        let added: Vec<&PageDiff> = diff.pages.iter().filter(|p| p.held_at.is_none() && matches!(p.source, PageSource::Page(_))).collect();
        if let Some(book) = book.as_mut() {
            book.reserve_parts(opened, limits, work)?;
        }
                .iter()
                .filter(|p| {
                    p.any()
                        && p.held_at.is_some()
                        && matches!((kind, p.source), (PartKind::Content, PageSource::Page(_)) | (PartKind::Styles, PageSource::MasterPage(_)))
                })
                .collect()
        };
        for (kind, name) in [(PartKind::Content, "content.xml"), (PartKind::Styles, "styles.xml")] {
            let pages = by_part(kind);
            let masters_wanted = kind == PartKind::Content && !pages_plan.back.pages.is_empty();
            let styles_wanted = kind == PartKind::Styles
                && (!plans.is_empty()
                    || pages_plan.back.any()
            if pages.is_empty() && !structural && !styles_wanted && !masters_wanted {
                continue;
            }
                return Err(WriteError::Unsupported("a line end in a package with no styles.xml to put its marker in"));
            }
                return Err(WriteError::Unsupported("a style sheet added or taken out in a package with no styles.xml to do it in"));
            }
                return Err(WriteError::Unsupported("a new layer in a package with no styles.xml to declare it in"));
            }
            let ctx = PartCtx {
                plans: pages_plan,
            }
            None => {}
        }
        // The entries of DiaCraft's own that the document file's items name, shared with the model and added before every other, and the manifest's row of their folder, which keeps them through a
        // save by another program.
        // **The folder's row is there whenever an entry of DiaCraft's is**: the document file alone is such an entry, and LibreOffice 26.8.2.2 dropped it on a save of a file whose manifest
        // listed it and not its folder (measured: a VSDX drawing of three texts saved as an `.odg`, whose data is the document file and no part), so the items on the document, its pages and its faces were
        // (A save that leaves the document file as the file has it leaves the manifest as it is too.) **A save that takes the last of them out takes the folder's row out with it**: a row for a folder the
        // package does not have is one a reader warns of.
        let folder = crate::ext::items::FOLDER;
            return Err(WriteError::Unsupported("opaque metadata cannot be replaced"));
        }
        // The pictures are looked at first: the package made is opened here for the first time, and a cap it passes because of them is told in their words (a save that asks
        // for a kind opens it again below, and would say any refusal as a fault of its own).
            tags.append(&mut out.edited);
        }
        tags.sort_unstable_by_key(EditedTag::key);
