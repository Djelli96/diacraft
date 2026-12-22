//! Opening draw.io files (the design of the draw.io import, section 5): `file.open` reads a file by its bytes, after the `.diacraft` and
//! `.odg` readers have declined it and before the VSDX reader (`cmd/file.rs`), with the reader of the `diacraft-mxfile` crate, finishes the drawing it made ([`finish`]) and makes it the
//! session's.
//!
//! **An import is a new drawing** (the design's 1.9), as a template is: the session keeps no file and no bytes (NP10), the drawing opens clean with nothing to undo, it is named after the
//! file's stem (`flow.drawio` is "flow": `.drawio.png`, `.drawio.svg`, `.drawio`, `.dio` and `.xml` are taken off), `file.save` is refused as it is for any drawing that has no file, and
//! `file.save_as` writes a `.diacraft` file, a VSDX type or an `.odg` from the model. The draw.io file is never written. Each page measures in the units the file says it has,
//! else those its paper implies, else the system's ([`show_in`]).
//!
//! **The file's own bytes decide**, whatever it is called (a draw.io file called `a.xml`, `a.dio` or nothing opens): a file the reader says is not a drawing of its kind (`NotMine`: another
//! root, an image that holds no drawing) goes on to the VSDX reader, whose refusal then says what it is not; any other refusal ends the open in words, with the class word, and the drawing
//! that was open stays as it was. **The memory** the read may use is what is left of the open's reservation after the file itself (`Limits::max_model_bytes`, at most the reader's
//! own). The finish uses the same reservation for the model and evaluator scratch. Desktop Open has released the file by then; the unattended caller
//! still holds its input. A finish that cannot fit is refused before the session takes the drawing, and **before the finish starts** when the memory the evaluator will hold for the drawing's biggest page, found from its formulas
//! (`diacraft_calc::commit_scratch_estimate`, kept under what the evaluator holds), does not fit beside the model ([`room::Room::finish_fits`]); the room's own count of the evaluator's
//! charges stays, and refuses what the estimate let by.
//!
//! * [`finish`] (`finish.rs`): every page worked out, the connectors the reader lists routed, their own labels put at their anchors, and what reads a route worked out again.
//! * [`words`] (`words.rs`): the card's sentences ([`Imported`], `import::words`), and the result's `imported` field.
//! * `paper` (`paper.rs`): which family of paper a page's size is, which decides the units of a page that says none.

pub mod finish;
pub mod words;
pub mod written;

/// open gives. The library shapes have been made instances of their masters and the page references written before this is called.
/// The owner's rulings of 2026-12-05. The reader's pages are in inches, and each page takes its measurement
mod units_tests;

#[cfg(test)]
mod tests {
                .args(["--exact", "drawiofile::tests::the_import_finish_must_fit_beside_the_live_model_before_replacing_the_drawing", "--nocapture"])
        // The open shows the pages in the system's units before the finish is measured, so the measure of this test holds them too.
        // The first pass dominates this file's overall peak. Isolate the subsequent production route pass to test its own admission boundary.
        for (limit, fits) in [(peaks.routing - 1, false), (peaks.routing, true)] {
            let mut steps = diacraft_calc::Budget::DEFAULT_STEPS - top.stats.steps;
        std::fs::write(&path, &bytes).unwrap();
        let unattended = read_unattended(&bytes, "two boxes");
        assert!(read_unattended(&bytes, "two boxes").unwrap_err().contains("out_of_memory"));
        held.set(free - unattended_exact);
        let (unattended, info) = read_unattended(&bytes, "two boxes").unwrap().unwrap();
    /// What the finish needs beside the model is found from the formulas of a drawing before it is worked out (`diacraft_calc::commit_scratch_estimate`), for each kind
    /// of drawing the counted tests read and at three sizes, and **is never over what the finish needs** (the model and the most the evaluator holds for a page, [`room::Room::measure`]):
    /// a drawing the estimate refuses is a drawing the finish would have refused. For a kind of shapes with no text it is within a quarter of it at 33 shapes; for a kind with text
    /// it counts the formats of one run, so it is closer to a half to nine tenths (the figures are printed).
    #[test]
                let estimate = read
                    .doc
                    .pages
                    .iter()
                    .map(|p| diacraft_calc::commit_scratch_estimate(&read.doc, diacraft_calc::Scope::Page(p.id)))
                    .max()
                    .unwrap_or(0);
                // A text of several runs (five `Character` rows) is read by its rows: the estimate was 0.39 of the scratch.
    /// The reader's charge for a drawing of pages of small shapes is at least what the finish needs beside the model (the engine's count of it and the evaluator's scratch
    /// For a drawing of a few shapes of each kind the counted-memory test reads, the charge is at least the engine's own count of the model (`held_bytes_of`): the reader
    /// never takes a drawing the engine's count refuses for the memory it holds. At 129 shapes as well, where `curves` was charged 4 percent under the count (the
    /// engine prices each cell of a row, and the reader priced it by the node alone); the count grows to the figure it keeps at a large size and the base the reader charges once
    /// matters less. (The memory the finish needs beside the model is [`a_drawing_whose_finish_needs_more_than_the_room_is_refused_before_any_page_is_worked_out`]'s.)
    /// A drawing of many shapes of one kind whose finish needs more than the room is refused **before the finish starts** (and so is a drawing of labels of several runs, `html`). The reader charges the model, and the finish
    /// needs the model and the memo of the evaluator beside it (1.2 to 2.5 times the model for a page of one kind, measured by [`room::Room::measure`]): a room the reader's charge fits and
    /// the finish does not was found out when the evaluator ran out of it, after it had worked its first cells. Each case gives the room as a share of the finish's need (the share the
    /// estimate of the finish reaches for the kind: a text's formats are counted by what one run holds, so a page of text is held less closely than a page of shapes with none), and
    /// asks for the words of the refusal, for no cell worked out, and for the drawing to open in the room the finish needs.
                .args(["--exact", "drawiofile::tests::unattended_read_counts_the_input_beside_the_model", "--nocapture"])
                .env(CHILD, "1")
                .output()
                .unwrap();
            assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
}
