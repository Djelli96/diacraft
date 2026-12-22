
/// The text of a shape and the rows it needs.
#[derive(Default)]
pub(crate) struct TextOut {
    pub text: Option<Text>,
    /// The cells of each `Paragraph` row, by `IX`.
    pub paragraphs: Vec<Vec<(&'static str, Cell)>>,
    /// The cells of each `Character` row, by `IX`.
    pub characters: Vec<Vec<(&'static str, Cell)>>,
    /// The `Field` rows, by `IX`: each value cell.
    pub fields: Vec<Cell>,
    /// Whether the text holds the frame of an object: as a child of the text box or in a paragraph. The model keeps nothing of such a frame, so the caller marks the
    /// shape.
    pub holds_object: bool,
    /// What each paragraph of the file named, in the file's order: its style's name, where each span begins and ends, and a stamp of its characters. The
    /// text's `OdfText` is made of it once the rows are in the shape's sheet.
    pub odf: Vec<ParaOdf>,
}

/// What a `text:span` named, or another element of the paragraph's text, and where it lay in its paragraph's characters.
pub(crate) struct SpanOdf {
    pub style: Option<usize>,
    pub name: Option<Arc<str>>,
    pub from: usize,
    pub to: usize,
    /// The `Character` row of the span's own text, when it has any.
    pub row: Option<u32>,
    /// Whether it is a `text:span` (its style is held with it), and not a hyperlink, a field or another element.
    pub span: bool,
    /// Its element, when it is not a `text:span` with no attribute but its style name.
    pub element: Option<Arc<RawElement>>,
    /// Where it was opened among the elements of its paragraph: of two runs over the same characters the one opened first is the outer.
    pub opened: usize,
}

/// What a paragraph named: see [`TextOut::odf`].
pub(crate) struct ParaOdf {
    pub style: Option<usize>,
    pub name: Option<Arc<str>>,
    /// The `Paragraph` row.
    pub row: u32,
    /// The `Character` row of the paragraph's own text, the characters no span holds (they read through the paragraph's style, text properties included), when it has any.
    pub own_row: Option<u32>,
    /// A stamp of the paragraph's characters and where its spans lie, as read.
    pub characters: diacraft_doc::Stamp,
    pub spans: Vec<SpanOdf>,
    /// Its element, when it is not a `text:p` with no attribute but its style name.
    pub element: Option<Arc<RawElement>>,
    /// The lists it is in, each held by the paragraph that opens it.
    pub levels: Vec<OdfListLevel>,
}

/// Reads the text children of `container` (a shape, or a frame's `draw:text-box`): its `text:p`, `text:h` and `text:list`. `skip` says
/// which other children belong to the shape and are not text. The shape's text chain is `shape_layers`, and `size` its text's size.
pub(crate) fn read<'t>(
    r: &mut Reader,
    names: &mut Names<'t>,
    cx: &mut Cx<'_>,
    container: &'t El,
    shape_layers: &[(Rc<Resolved>, Serves)],
    size: f64,
) -> Result<TextOut, OdgError> {
    let mut st = State {
        shape_layers,
        size,
        paragraphs: Numbering::default(),
        characters: Numbering::default(),
        fields: Vec::new(),
        paras: Vec::new(),
        base: None,
        holds_object: false,
        levels: Vec::new(),
    };
    for child in container.elements() {
        let mark = names.enter(child);
        st.holds_object |= super::shapes::frame_holds_object(names, child);
        match names.element(child) {
            (Ns::Text, "p" | "h") => {
                r.saw_element();
                paragraph(r, names, cx, child, &mut st, None)?;
            }
            (Ns::Text, "list") => {
                r.saw_element();
                list(r, names, cx, child, &mut st, None, 1)?;
            }
            _ => {}
        }
        names.leave(mark);
    }
    finish(r, st)
}

/// Whether `el` is a text child of a shape (what [`read`] reads).
pub(crate) fn is_text<'t>(names: &Names<'t>, el: &'t El) -> bool {
    matches!(names.element(el), (Ns::Text, "p" | "h" | "list"))
}

/// The text and rows of everything read.
fn finish(r: &mut Reader, st: State<'_>) -> Result<TextOut, OdgError> {
    let State { paragraphs, characters, fields, paras, holds_object, .. } = st;
    // A paragraph that holds nothing but marks is as empty as one that holds nothing: the marks are not held when the text is empty. (A drawing object a paragraph holds alone is no
    // exception: the shape keeps the empty text's paragraph whole, the object in it, as its own markup, `shapes::keep_empty_text`.)
        return Ok(TextOut { holds_object, ..TextOut::default() });
    }
    Ok(TextOut {
        text: Some(Text { parts, ..Default::default() }),
        paragraphs: paragraphs.rows,
        characters: characters.rows,
        fields,
        holds_object,
        odf,
    })
}

    let flush = |chars: &mut String, parts: &mut Vec<TextPart>| {
        if !chars.is_empty() {
            parts.push(TextPart::Chars(std::sync::Arc::from(std::mem::take(chars))));
        }
    };
    let mut odf: Vec<ParaOdf> = Vec::with_capacity(paras.len());
    for (i, para) in paras.into_iter().enumerate() {
        odf.push(para.odf);
        if i > 0 {
            chars.push('\n');
        }
        let first_row = para.pieces.iter().find_map(|p| match p {
            Piece::Chars { row, .. } | Piece::Field { row, .. } => Some(*row),
            Piece::Raw(_) => None,
        });
        let opens_cp = first_row.filter(|row| prev_cp != Some(*row));
        let opens_pp = (prev_pp != Some(para.row)).then_some(para.row);
        if opens_cp.is_some() || opens_pp.is_some() {
            flush(&mut chars, &mut parts);
        }
        if let Some(row) = opens_cp {
            parts.push(TextPart::Cp(row));
            prev_cp = Some(row);
        }
        if let Some(row) = opens_pp {
            parts.push(TextPart::Pp(row));
            prev_pp = Some(row);
        }
        for piece in para.pieces {
            // A zero-width mark: the run in force is not changed, and the characters before it are a part of their own.
            if let Piece::Raw(node) = piece {
                flush(&mut chars, &mut parts);
                parts.push(TextPart::OdfRaw(Box::new(node)));
                continue;
            }
            let row = match &piece {
                Piece::Chars { row, .. } | Piece::Field { row, .. } => *row,
                Piece::Raw(_) => continue,
            };
            if prev_cp != Some(row) {
                flush(&mut chars, &mut parts);
                parts.push(TextPart::Cp(row));
                prev_cp = Some(row);
            }
            match piece {
                Piece::Chars { text, .. } if chars.is_empty() => chars = text,
                Piece::Chars { text, .. } => chars.push_str(&text),
                Piece::Field { ix, shown, .. } => {
                    flush(&mut chars, &mut parts);
                    parts.push(TextPart::Fld { ix, text: std::sync::Arc::from(shown) });
                }
                Piece::Raw(_) => {}
            }
        }
    }
    flush(&mut chars, &mut parts);
