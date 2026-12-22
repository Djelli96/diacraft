/// The kinds of marker, by the section each names a row of.
#[derive(Clone, Copy, PartialEq, Eq)]
        match local {
            "cp" => Some(Marker::Character),
            "pp" => Some(Marker::Paragraph),
            "tp" => Some(Marker::Tabs),
            _ => None,
        }
    }

        match self {
            Marker::Character => TextPart::Cp(ix),
            Marker::Paragraph => TextPart::Pp(ix),
            Marker::Tabs => TextPart::Tp(ix),
        }
    }

        match self {
            Marker::Character => &of.character,
            Marker::Paragraph => &of.paragraph,
            Marker::Tabs => &of.tabs,
        }
    }
}

