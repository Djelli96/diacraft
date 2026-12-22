//! The figures, in the family's drawing words (`kit.rs`): DiaCraft's own drawings from each
//! master's M18, never a tracing. The four report masters draw their table in `behave.rs`.

/// The figure of master `id` in the family's drawing words; "" for a master of another stencil.
pub(in crate::stencil) fn figure(id: &str) -> &'static str {
    match id {
        // A filled half is hatched (the figure's fill is the shape's): the menu's choice shows one.
        "pe-annotations.interface-point-1" => {
            "C .5 .5 .5; M 0 .5 L 1 .5; {User.Half<>1}M .1 .7 L .9 .7; {User.Half<>1}M .25 .88 L .75 .88; {User.Half<>2}M .1 .3 L .9 .3; {User.Half<>2}M .25 .12 L .75 .12"
        }
        "pe-annotations.interface-point-2" => {
            "G .5 0 1 .5 .5 1 0 .5; M 0 .5 L 1 .5; {User.Half<>1}M .2 .7 L .8 .7; {User.Half<>1}M .35 .85 L .65 .85; {User.Half<>2}M .2 .3 L .8 .3; {User.Half<>2}M .35 .15 L .65 .15"
        }
        "pe-annotations.off-sheet-label-1" => "G 0 0 .83 0 1 .5 .83 1 0 1",
        "pe-annotations.off-sheet-label-2" => "G .17 0 1 0 1 1 .17 1 0 .5",
        "pe-annotations.off-sheet-label-3" => "G .167 0 .83 0 1 .5 .83 1 .167 1 0 .5",
        "pe-annotations.callout-1" => "^R 0 0 1 1; M 0 0 L 1 0; M 0 0 L -.15 -1",
        "pe-annotations.callout-2" => "R 0 0 1 1; M 0 0 L -.4 -.5",
        "pe-annotations.callout-3" => "^R 0 0 1 1; M 0 0 L 1 0; M 0 0 L -.1 -.6 L -.3 -.6",
        "pe-annotations.callout-4" => "^R 0 0 1 1; M 0 0 L 1 0",
        "pe-annotations.callout-5" => "R 0 0 1 1",
        "pe-annotations.callout-6" => "C .5 .5 .5",
        "pe-annotations.slope" => "^R 0 0 1 1; G 0 .1 .25 .1 .25 .9",
        "pe-annotations.6-pt-text" | "pe-annotations.8-pt-text" | "pe-annotations.10-pt-text" => "^R 0 0 1 1",
        "pe-annotations.6-pt-text-and-line" | "pe-annotations.8-pt-text-and-line" | "pe-annotations.10-pt-text-and-line" => "^R 0 0 1 1; M 0 0 L 1 0",
        _ => "",
    }
}
