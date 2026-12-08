//! The figures, in the family's drawing words (`kit.rs`): DiaCraft's own drawings from each master's
//! M18, never a tracing: set screws, rivets, washers and pins in side and top views (Hide Hidden Detail leaves the hidden lines out).

/// The figure of master `id` in the family's drawing words; "" for a master of another stencil.
pub(in crate::stencil) fn figure(id: &str) -> &'static str {
    match id {
        "me-fasteners-2.square-head-set" => {
            "R 0 0 .3 1; M 0.3 .2 L 1 .2 L 1 .8 L 0.3 .8; M 1 .2 L 1 .8; {User.HideHiddenDetail=1}M .55 .3 L 1 .3; {User.HideHiddenDetail=1}M .55 .7 L 1 .7; {User.HideHiddenDetail=1}M -.03 .5 L .35 .5; {User.HideHiddenDetail=1}M .42 .5 L .48 .5; {User.HideHiddenDetail=1}M .55 .5 L 1.03 .5"
        }
        "me-fasteners-2.square-set-top" => {
            "R 0 0 1 1; ~C .5 .5 .25; {User.HideHiddenDetail=1}M .5 .1 L .5 .9; {User.HideHiddenDetail=1}M .1 .5 L .9 .5"
        }
        "me-fasteners-2.slotted-head-set" => {
            "M 0 .2 L 1 .2 L 1 .8 L 0 .8 Z; M 0 .42 L .12 .42; M 0 .58 L .12 .58; {User.HideHiddenDetail=1}M .55 .3 L 1 .3; {User.HideHiddenDetail=1}M .55 .7 L 1 .7"
        }
        "me-fasteners-2.slotted-set-top" => "C .5 .5 .5; M .1 .42 L .9 .42; M .1 .58 L .9 .58",
        "me-fasteners-2.hex-head-set" => {
            "R 0 0 .3 1; M 0 .3 L .3 .3; M 0 .7 L .3 .7; M 0.3 .2 L 1 .2 L 1 .8 L 0.3 .8; M 1 .2 L 1 .8; {User.HideHiddenDetail=1}M .55 .3 L 1 .3; {User.HideHiddenDetail=1}M .55 .7 L 1 .7; {User.HideHiddenDetail=1}M -.03 .5 L .35 .5; {User.HideHiddenDetail=1}M .42 .5 L .48 .5; {User.HideHiddenDetail=1}M .55 .5 L 1.03 .5"
        }
        "me-fasteners-2.hex-set-top" => {
            "G .25 .067 .75 .067 1 .5 .75 .933 .25 .933 0 .5; ~C .5 .5 .25; {User.HideHiddenDetail=1}M .5 .1 L .5 .9; {User.HideHiddenDetail=1}M .1 .5 L .9 .5"
        }
        "me-fasteners-2.hex-bevel-head-set" => {
            "G 0 .1 .05 0 .3 0 .3 1 .05 1 0 .9; M .05 .3 L .3 .3; M .05 .7 L .3 .7; M 0.3 .2 L 1 .2 L 1 .8 L 0.3 .8; M 1 .2 L 1 .8; {User.HideHiddenDetail=1}M .55 .3 L 1 .3; {User.HideHiddenDetail=1}M .55 .7 L 1 .7; {User.HideHiddenDetail=1}M -.03 .5 L .35 .5; {User.HideHiddenDetail=1}M .42 .5 L .48 .5; {User.HideHiddenDetail=1}M .55 .5 L 1.03 .5"
        }
        "me-fasteners-2.hex-bevel-set-top" => "G .25 .067 .75 .067 1 .5 .75 .933 .25 .933 0 .5; ~C .5 .5 .43; ~C .5 .5 .25",
        "me-fasteners-2.fluted-head-set" => {
            "R 0 0 .3 1; M 0 .2 L .3 .2; M 0 .4 L .3 .4; M 0 .6 L .3 .6; M 0 .8 L .3 .8; M 0.3 .2 L 1 .2 L 1 .8 L 0.3 .8; M 1 .2 L 1 .8; {User.HideHiddenDetail=1}M .55 .3 L 1 .3; {User.HideHiddenDetail=1}M .55 .7 L 1 .7; {User.HideHiddenDetail=1}M -.03 .5 L .35 .5; {User.HideHiddenDetail=1}M .42 .5 L .48 .5; {User.HideHiddenDetail=1}M .55 .5 L 1.03 .5"
        }
        "me-fasteners-2.fluted-set-top" => {
            "C .5 .5 .5; M .5 .5 L .5 .8; M .5 .5 L .76 .65; M .5 .5 L .76 .35; M .5 .5 L .5 .2; M .5 .5 L .24 .35; M .5 .5 L .24 .65"
        }
        "me-fasteners-2.round-head-rivet" => {
            "M .3 0 A .3 1 0 .5 Z; M 0.3 .25 L 1 .25 L 1 .75 L 0.3 .75; M -.03 .5 L .3 .5; M .38 .5 L .45 .5; M .52 .5 L 1.03 .5"
        }
        "me-fasteners-2.thin-round-head-rivet" => {
            "M .25 0 A .25 1 .05 .5 Z; M 0.25 .25 L 1 .25 L 1 .75 L 0.25 .75; M -.03 .5 L .3 .5; M .38 .5 L .45 .5; M .52 .5 L 1.03 .5"
        }
        "me-fasteners-2.truss-head-rivet" => {
            "M .2 0 A .2 1 0 .5 Z; M 0.2 .25 L 1 .25 L 1 .75 L 0.2 .75; M -.03 .5 L .3 .5; M .38 .5 L .45 .5; M .52 .5 L 1.03 .5"
        }
        "me-fasteners-2.pan-head-rivet" => {
            "G 0 .2 .25 0 .25 1 0 .8; M 0.25 .25 L 1 .25 L 1 .75 L 0.25 .75; M -.03 .5 L .3 .5; M .38 .5 L .45 .5; M .52 .5 L 1.03 .5"
        }
        "me-fasteners-2.collar-head-rivet" => {
            "M .2 .05 A .2 .95 0 .5 Z; R .2 .15 .3 .85; M 0.3 .25 L 1 .25 L 1 .75 L 0.3 .75; M -.03 .5 L .3 .5; M .38 .5 L .45 .5; M .52 .5 L 1.03 .5"
        }
        "me-fasteners-2.flat-head-rivet" => {
            "R 0 0 .12 1; M 0.12 .25 L 1 .25 L 1 .75 L 0.12 .75; M -.03 .5 L .3 .5; M .38 .5 L .45 .5; M .52 .5 L 1.03 .5"
        }
        "me-fasteners-2.countersunk-rivet-1" => {
            "G 0 0 .25 .25 .25 .75 0 1; M 0.25 .25 L 1 .25 L 1 .75 L 0.25 .75; M -.03 .5 L .3 .5; M .38 .5 L .45 .5; M .52 .5 L 1.03 .5"
        }
        "me-fasteners-2.countersunk-rivet-2" => {
            "M 0 0 L .25 .25 L .25 .75 L 0 1 A 0 0 -.08 .5 Z; M 0.25 .25 L 1 .25 L 1 .75 L 0.25 .75; M -.03 .5 L .3 .5; M .38 .5 L .45 .5; M .52 .5 L 1.03 .5"
        }
        "me-fasteners-2.washer" => {
            "R 0 0 1 .35; R 0 .65 1 1; M 0 .05 L .9 .35; M .1 0 L 1 .3; M 0 .7 L .9 1; M .1 .65 L 1 .95; {User.HideHiddenDetail=1}M 0 .35 L 0 .65; {User.HideHiddenDetail=1}M 1 .35 L 1 .65"
        }
        "me-fasteners-2.washer-top" => "C .5 .5 .5; ~C .5 .5 .25",
        "me-fasteners-2.washer-chamfer" => "G 0 0 1 0 1 .3 0 .35; G 0 .65 1 .7 1 1 .3 1 0 .9; {User.HideHiddenDetail=1}M 0 .35 L 0 .65",
        "me-fasteners-2.washer-top-chamfer" => "C .5 .5 .5; ~C .5 .5 .42; ~C .5 .5 .25",
        "me-fasteners-2.spring-lock-washer" => "R 0 0 1 .35; R 0 .65 1 1; M 0 .1 L 1 .25; {User.HideHiddenDetail=1}M 0 .35 L 0 .65",
        "me-fasteners-2.spring-lock-washer-top" => "C .5 .5 .5; ~C .5 .5 .3; M .45 .8 L .55 .98",
        "me-fasteners-2.taper-pin" => "M .05 .25 L .95 .32 A .95 .68 1 .5 L .05 .75 A .05 .25 0 .5; {User.HideHiddenDetail=1}M .4 .3 L .4 .7",
        "me-fasteners-2.stud" => {
            "R 0 .2 1 .8; M 0 .3 L .3 .3; M 0 .7 L .3 .7; M .7 .3 L 1 .3; M .7 .7 L 1 .7; {User.HideHiddenDetail=1}M .3 .2 L .3 .8; {User.HideHiddenDetail=1}M .7 .2 L .7 .8"
        }
        "me-fasteners-2.ball-plunger" => {
            "R 0 .15 .85 .85; M 0 .25 L .85 .25; M 0 .75 L .85 .75; ~C .9 .5 .06; M .2 .5 L .3 .6 L .4 .4 L .5 .6 L .6 .4 L .7 .5"
        }
        _ => "",
    }
}
