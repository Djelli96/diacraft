/// Text as it compares: a plain element's text as it is, and a paragraph's as **one string** as long as the text and no longer: one space for
/// a run of one, and a counted run (`text:s` with a count past what is worth writing out) as `RUN_OPEN`, the count and `RUN_CLOSE`.
#[derive(Debug, PartialEq, Eq)]
        let mut h = Hash::new(b'T');
        match self {
            Txt::Plain(s) => {
                h.byte(0);
                h.str(s);
            }
            Txt::Para(s) => {
                h.byte(1);
                h.str(s);
            }
        }
        h.finish()
    }

