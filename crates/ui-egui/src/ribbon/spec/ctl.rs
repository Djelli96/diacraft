/// The rows of the Reroute menu of a connector's right-click menu: when it may take a new path, the one the connector has marked. **Their ids are ours**; the
/// words are the Connector tab's Reroute list (Freely, As Needed, Never, On Crossover), and the order is the order of the codes 0, 1, 2 and 3.
    c("ConnectorRerouteFreely", i(Base::Connector)).g(n_!("Reroute Freely")).check().cmd_with("connector.reroute", r#"{"mode":"freely"}"#),
    c("ConnectorRerouteAsNeeded", i(Base::Connector)).g(n_!("Reroute As Needed")).check().cmd_with("connector.reroute", r#"{"mode":"as_needed"}"#),
    c("ConnectorRerouteNever", i(Base::Connector)).g(n_!("Never Reroute")).check().cmd_with("connector.reroute", r#"{"mode":"never"}"#),
    c("ConnectorRerouteOnCrossover", i(Base::Connector))
        .g(n_!("Reroute on Crossover"))
        .check()
        .cmd_with("connector.reroute", r#"{"mode":"on_crossover"}"#),
];

/// Styles, the large button: the Quick Styles gallery, live whatever the selection with its rows greyed as the ribbon's are.
pub(crate) const MINI_STYLES: Ctl =
    c("MiniStyles", i(Base::Swatches)).l(n_!("Styles")).cmd("format.quickStyle").menu(STYLES_ITEMS).body(Body::QuickStyles);
/// Bring to Front as a split button: its own part runs the order, its arrow opens the ribbon's two rows; it waits for a shape to move past.
pub(crate) const MINI_BRING_TO_FRONT: Ctl =
    c("MiniBringToFront", i(Base::Front)).g(n_!("Bring to Front")).split(FRONT_ITEMS).cmd_with("arrange.order", r#"{"to":"front"}"#);
/// Send to Back, as Bring to Front.
pub(crate) const MINI_SEND_TO_BACK: Ctl =
    c("MiniSendToBack", i(Base::Back)).g(n_!("Send to Back")).split(BACK_ITEMS).cmd_with("arrange.order", r#"{"to":"back"}"#);
/// One control.
#[derive(Clone, Copy, Debug)]
pub struct Ctl {
    /// The control's id in the map (`Cut`, `FillColorGallery`).
    pub id: &'static str,
    /// The caption.
    pub label: &'static str,
    /// The context of the caption's row in a catalog: the ribbon's, or one of its own where the same English text means another thing at another place ([`Ctl::of`]).
    pub context: &'static str,
    /// The map confirms [`Ctl::label`].
    pub confirmed: bool,
    pub icon: Icon,
    pub kind: Kind,
    /// The command it runs: an engine command or one of the window's ([`crate::commands`]). `None`: it does nothing yet.
    pub command: Option<&'static str>,
    /// The parameters it runs the command with, as the text of a JSON object (`""`: none).
    pub args: &'static str,
    /// What it shows of the selection, if it stands for a style or an alignment.
    pub press: Press,
    /// The colours at the top of its menu, if it is a colour menu: it runs `command` with the colour.
    pub palette: Option<Palette>,
    /// How its row in a menu draws its sample.
    pub sample: Sample,
    /// What its row in a menu is marked for, in the state of the page.
    pub mark: Mark,
    /// What its menu holds before its items.
    pub body: Body,
    /// The controls inside a menu, split button or gallery.
    pub items: &'static [Ctl],
    /// Its KeyTip, the key to type at its tab's level. `""`: it has none and shows no box.
    pub key: &'static str,
}

        self.label = label;
        self.confirmed = true;
        self
    }

    /// The caption, which the map does not give: ours until a source confirms one.
        self.label = label;
        self.confirmed = false;
        self
    }

    /// The context of the caption's row in a catalog, for a caption whose English text means another thing at another place of the ribbon. The caption is marked with the
    /// same context (`nc_!`), which puts the row in the list of translated words.
        self.kind = Kind::Check;
        self
    }

    /// A line between two groups of rows of a menu: no caption is drawn, and it has no command or key.
        self.command = Some(command);
        self
    }

    /// The command it runs, with these parameters (the text of a JSON object).
        self.press = press;
        self
    }

    /// A menu that opens with a palette of colours; a press on one runs `command` with it under `key`.
        let none = match none {
            Some(text) => Some(Caption { text, confirmed: false }),
            None => None,
        };
        self.palette = Some(Palette {
            key,
            none,
            more: Caption { text: n_!("More Colors..."), confirmed: false },
            default: Caption { text: n_!("Use Default"), confirmed: false },
            themed: true,
            keyed: false,
        });
        self
    }

    /// The rows of its palette take their KeyTips.
        if let Some(mut palette) = self.palette {
            palette.keyed = true;
            self.palette = Some(palette);
        }
        self
    }

        self.sample = sample;
        self
    }

    /// A row that is marked while the page is in the state `mark` names.
        self.mark = mark;
        self
    }

    /// A menu that opens with a list the window makes (`Body`).
    /// The caption in the window's language: the row of [`Ctl::context`], else the ribbon's row, else the English text.
    pub(crate) fn caption(&self) -> &'static str {
        ribbon_label_in(self.context, self.label)
    }

    /// This control and every control inside it, depth first.
    pub fn walk(&self, f: &mut impl FnMut(&Ctl)) {
        f(self);
        for item in self.items {
            item.walk(f);
        }
    }
}

