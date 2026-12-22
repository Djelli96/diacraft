/// The two foreign formats a file can visit from, and the two the content check has lists for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
    /// A VSDX package (any of the six types), and what is not another format: a file that is nothing is refused by the reader, in its own words.
    Vsdx,
    /// An OpenDocument drawing: a package or a flat file.
    Odg,
}

impl Format {
    match format {
        Format::Vsdx if name == CONTENT_TYPES_ITEM => name.to_owned(),
        Format::Vsdx => part_label("a part", name).to_string(),
        Format::Odg => diacraft_odg::part_label(name).to_owned(),
    }
}

    match format {
        Format::Vsdx => diacraft_vsdx::compare_content(a, b, &Limits::default()).map_err(|e| e.class()),
        Format::Odg => diacraft_odg::compare_content(a, b, &diacraft_odg::Limits::default()).map_err(|e| e.class()),
    }
}

/// The content line of two files, `a` the source and `b` the file a Save As wrote of it, as `compare --content` tells it: the check made, or not made and why. The time of that save is the one
fn content_of(format: Format, a: &[u8], b: &[u8]) -> Value {
    content_of_a_trip(format, a, b)
}

/// `compare --content FIRST SECOND`: the content check on two files of one format.
pub fn compare_content(args: &CompareArgs) -> Result<(), Failure> {
    let cap = package_file_cap(&Limits::default());
    let from_disk = |path: &str| read_file(Path::new(path), cap).map_err(|e| Failure::Message(format!("cannot read the file: {e}")));
    let (first, second) = (from_disk(&args.first)?, from_disk(&args.second)?);
    let (a, b) = (format_of(Path::new(&args.first), &first), format_of(Path::new(&args.second), &second));
    let format = match (a, b) {
        (Some(a), Some(b)) if a == b => a,
        (Some(a), Some(b)) => {
            return Err(Failure::Message(format!(
                "the two files are of different formats ({} and {}): the content check compares two files of one format",
                a.word(),
                b.word()
            )));
        }
        _ => {
            return Err(Failure::Message(
                "a .diacraft file has no content check of its own: compare the files it came from, or the files a trip through .diacraft wrote"
                    .to_owned(),
            ));
        }
    };
        "content": content_of(format, &first, &second),
    });
    write_line(&line(&report)?)
}

