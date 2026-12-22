//! The figures, in the family's drawing words (`kit.rs`): DiaCraft's own drawings from each master's
//! M18, never a tracing. A weld symbol stands on the reference line at the box's foot (the other side of the joint); the arrow carries a reference line, its arrow and its tail.

/// The figure of master `id` in the family's drawing words; "" for a master of another stencil.
pub(in crate::stencil) fn figure(id: &str) -> &'static str {
    match id {
        "me-welding-symbols.arrow" => {
            "M .25 .5 L .85 .5; M .25 .5 L 0 0; S 0 0 .11 .06 .04 .12; M .85 .5 L 1 .65; M .85 .5 L 1 .35; {User.ShowAllAroundCircle=0}~C .25 .5 .04"
        }
        "me-welding-symbols.arrow-with-bend" => {
            "M .35 .5 L .85 .5; M .35 .5 L .2 .2 L 0 0; S 0 0 .11 .06 .04 .12; M .85 .5 L 1 .65; M .85 .5 L 1 .35; {User.ShowAllAroundCircle=0}~C .35 .5 .04"
        }
        "me-welding-symbols.additional-arrow" => "M 0 .5 L 1 .5",
        "me-welding-symbols.text-block" => "^R 0 0 1 1",
        "me-welding-symbols.fillet" => "G 0 0 1 0 0 1",
        "me-welding-symbols.square-groove" => "M .2 0 L .2 1; M .8 0 L .8 1",
        "me-welding-symbols.v-groove" => "M 0 1 L .5 0 L 1 1",
        "me-welding-symbols.bevel-groove" => "M .2 1 L .2 0 L 1 1",
        "me-welding-symbols.u-groove" => "M .5 0 L .5 .4; M 0 1 A 1 1 .5 .4",
        "me-welding-symbols.j-groove" => "M .2 1 L .2 0; M .2 .4 A 1 1 .65 .55",
        "me-welding-symbols.flare-v-groove" => "M 0 1 A 0 0 .3 .5; M 1 1 A 1 0 .7 .5",
        "me-welding-symbols.flare-bevel-groove" => "M .2 1 L .2 0; M 1 1 A 1 0 .7 .5",
        "me-welding-symbols.scarf" => "M .1 0 L .6 1; M .4 0 L .9 1",
        "me-welding-symbols.spot" => "{User.AlternateShape=1}~C .5 .5 .45; {User.AlternateShape=0}~C .5 .5 .25",
        "me-welding-symbols.resistance-seam" => "~C .5 .5 .4; M 0 .4 L 1 .4; M 0 .6 L 1 .6",
        "me-welding-symbols.slot-plug" => "R .1 0 .9 .8",
        "me-welding-symbols.stud" => "~C .5 .5 .45; M .2 .2 L .8 .8; M .2 .8 L .8 .2",
        "me-welding-symbols.surfacing" => "M 0 0 A .5 0 .25 1; M .5 0 A 1 0 .75 1",
        "me-welding-symbols.flange-edge" => "M .3 1 L .3 .4 A 0 0 .2 .1; M .7 1 L .7 .4 A 1 0 .8 .1",
        "me-welding-symbols.flange-corner" => "M .3 1 L .3 0; M .7 1 L .7 .4 A 1 0 .8 .1",
        "me-welding-symbols.backing" => "M 0 0 A 1 0 .5 1",
        "me-welding-symbols.backing-spacer" => "R .2 0 .8 1",
        "me-welding-symbols.melt-thru" => "S 0 1 .15 .5 .5 .05 .85 .5 1 1",
        "me-welding-symbols.insert" => "R .2 0 .8 .6",
        "me-welding-symbols.contours" => "M 0 .3 A 1 .3 .5 .7",
        "me-welding-symbols.contours-angled" => "M 0 0 A 1 1 .3 .7",
        "me-welding-symbols.field-weld" => "M .2 0 L .2 1; S .2 1 .9 .82 .2 .64",
        _ => "",
    }
}
