//! The figures, in the family's drawing words (`kit.rs`): DiaCraft's own drawings from each
//! master's M18 and the valve convention (one square envelope per position, the ports on the envelope at rest, arrows for the flow paths and T-marks for blocked ports),
//! never a tracing. Show Extensions draws the ports' lines out to the handles; Infinite Positions draws the two lines along the envelopes.

/// The figure of master `id` in the family's drawing words; "" for a master of another stencil.
pub(in crate::stencil) fn figure(id: &str) -> &'static str {
    match id {
        "me-fluid-power-valves.2-2-valve" => {
            "R 0 0 .5 1; R .5 0 1 1; M .25 .1 L .25 .9; {NOT(OR(User.Arrows=1,User.Arrows=3))}M .2 .75 L .25 .9 L .3 .75; {OR(User.Arrows=1,User.Arrows=4)}M .2 .25 L .25 .1 L .3 .25; \
             M .75 0 L .75 .3; M .7 .3 L .8 .3; M .75 1 L .75 .7; M .7 .7 L .8 .7; {User.ShowExtensions<>1}M .75 1 L .75 1.5; {User.ShowExtensions<>1}M .75 0 L .75 -.5; \
             {User.InfinitePositions<>1}M 0 1.08 L 1 1.08; {User.InfinitePositions<>1}M 0 -.08 L 1 -.08"
        }
        "me-fluid-power-valves.3-2-valve" => {
            "R 0 0 .5 1; R .5 0 1 1; M .125 0 L .375 1; M .33 .85 L .375 1 L .4 .84; M .375 0 L .375 .25; M .33 .25 L .42 .25; M .625 0 L .625 1; M .58 .85 L .625 1 L .67 .85; \
             M .875 0 L .875 .25; M .83 .25 L .92 .25; {User.ShowExtensions<>1}M .625 0 L .625 -.5; {User.InfinitePositions<>1}M 0 1.08 L 1 1.08"
        }
        "me-fluid-power-valves.4-2-valve" => {
            "R 0 0 .5 1; R .5 0 1 1; M .125 0 L .125 1; M .08 .85 L .125 1 L .17 .85; M .375 1 L .375 0; M .33 .15 L .375 0 L .42 .15; M .625 0 L .875 1; M .83 .86 L .875 1 L .89 .84; \
             M .875 0 L .625 1; M .61 .84 L .625 1 L .67 .86; {User.ShowExtensions<>1}M .625 0 L .625 -.5; {User.InfinitePositions<>1}M 0 1.08 L 1 1.08"
        }
        "me-fluid-power-valves.5-2-valve" => {
            "R 0 0 .5 1; R .5 0 1 1; M .125 0 L .125 1; M .08 .85 L .125 1 L .17 .85; M .375 1 L .375 0; M .33 .15 L .375 0 L .42 .15; M .25 0 L .25 .25; M .21 .25 L .29 .25; \
             M .625 0 L .875 1; M .875 0 L .625 1; M .75 0 L .75 .25; M .71 .25 L .79 .25; {User.InfinitePositions<>1}M 0 1.08 L 1 1.08"
        }
        "me-fluid-power-valves.4-3-valve" => {
            "R 0 0 .333 1; R .333 0 .667 1; R .667 0 1 1; M .083 0 L .083 1; M .25 1 L .25 0; M .417 0 L .417 .25; M .38 .25 L .45 .25; M .583 0 L .583 .25; M .55 .25 L .62 .25; \
             M .417 1 L .417 .75; M .38 .75 L .45 .75; M .583 1 L .583 .75; M .55 .75 L .62 .75; M .75 0 L .917 1; M .917 0 L .75 1; {User.InfinitePositions<>1}M 0 1.08 L 1 1.08"
        }
        "me-fluid-power-valves.5-3-valve" => {
            "R 0 0 .333 1; R .333 0 .667 1; R .667 0 1 1; M .1 0 L .1 1; M .233 1 L .233 0; M .4 0 L .4 .25; M .37 .25 L .43 .25; M .5 0 L .5 .25; M .47 .25 L .53 .25; \
             M .6 0 L .6 .25; M .57 .25 L .63 .25; M .4 1 L .4 .75; M .37 .75 L .43 .75; M .6 1 L .6 .75; M .57 .75 L .63 .75; M .75 0 L .9 1; M .9 0 L .75 1; {User.InfinitePositions<>1}M 0 1.08 L 1 1.08"
        }
        "me-fluid-power-valves.cartridge-valve" => {
            "R 0 0 1 1; M .5 0 L .5 -.25; M 1 .3 L 1.3 .3; M .5 1 L .5 1.1; M .2 .4 L .5 .25 L .8 .4; M .5 .25 L .5 .8"
        }
        "me-fluid-power-valves.restrictor-valve" => {
            "M 0 .5 L 1 .5; M .3 1 A .7 1 .5 .6; M .3 0 A .7 0 .5 .4; {User.NonAdjustable=1}M .3 0 L .7 1; {User.NonAdjustable=1}M .62 .95 L .7 1 L .7 .85"
        }
        "me-fluid-power-valves.gate-valve" => {
            "M 0 .5 L .3 .5; M .7 .5 L 1 .5; G .3 0 .5 .5 .3 1; G .7 0 .5 .5 .7 1; {User.NormallyClosed<>1}M .5 0 L .5 1; {User.NonAdjustable=1}M .3 0 L .7 1"
        }
        "me-fluid-power-valves.one-way-restrictor" => {
            "M 0 1 L .2 1 L .2 .25 L .8 .25 L .8 1 L 1 1; M .2 1 L .8 1; M .4 1.15 A .6 1.15 .5 1.05; M .4 .85 A .6 .85 .5 .95; ~C .5 .35 .04; M .44 .25 L .5 .45 L .56 .25; \
             {User.NotEnclosed=1}M .1 0 L .9 0 L .9 1.3 L .1 1.3 Z"
        }
        "me-fluid-power-valves.flow-control" => {
            "R .2 0 .8 1; M 0 .5 L .2 .5; M .8 .5 L 1 .5; M .4 .8 A .6 .8 .5 .6; M .4 .2 A .6 .2 .5 .4; M .35 .1 L .65 .9"
        }
        "me-fluid-power-valves.flow-divider" => {
            "R .2 0 .8 1; M 0 .75 L .2 .75; M 0 .25 L .2 .25; M .8 .5 L 1 .5; M .35 .85 A .65 .85 .5 .7; M .35 .15 A .65 .15 .5 .3"
        }
        "me-fluid-power-valves.non-return" => {
            "M 0 .5 L .35 .5; M .65 .5 L 1 .5; M .55 .2 L .4 .5 L .55 .8; ~C .5 .5 .08; {User.Pilot<>3}M .6 .5 L .65 .7 L .7 .3 L .75 .7 L .8 .5; {User.Pilot<3}M .5 .9 L .5 1"
        }
        "me-fluid-power-valves.shuttle-valve" => {
            "R .1 .1 .9 .9; M 0 .5 L .1 .5; M .9 .5 L 1 .5; M .5 .1 L .5 -.5; ~C .5 .5 .06; M .2 .2 L .3 .5 L .2 .8; M .8 .2 L .7 .5 L .8 .8"
        }
        "me-fluid-power-valves.quick-exhaust" => {
            "R .1 .1 .9 .9; M 0 .5 L .1 .5; M .9 .5 L 1 .5; M .6 .1 L .6 -.3; ~G .55 -.3 .65 -.3 .6 -.5; ~C .4 .5 .06"
        }
        "me-fluid-power-valves.coupling-connected" => {
            "M 0 .5 L .45 .5; M .55 .5 L 1 .5; G .38 .3 .48 .5 .38 .7; G .62 .3 .52 .5 .62 .7; {User.Valves<2}~C .3 .5 .05; {User.Valves<>3}~C .7 .5 .05; {User.NotEnclosed=1}M .2 .1 L .8 .1 L .8 .9 L .2 .9 Z"
        }
        "me-fluid-power-valves.coupling-disconnected" => {
            "M 0 .5 L .35 .5; M .65 .5 L 1 .5; G .28 .3 .38 .5 .28 .7; G .72 .3 .62 .5 .72 .7; {User.Valves<2}~C .2 .5 .05; {User.Valves<>3}~C .8 .5 .05; {User.NotEnclosed=1}M .1 .1 L .9 .1 L .9 .9 L .1 .9 Z"
        }
        "me-fluid-power-valves.pressure-relief" => {
            "R .25 0 .75 1; M 0 .5 L .25 .5; M .75 .5 L 1 .5; M .35 .1 L .65 .9; M .58 .82 L .65 .9 L .66 .8; M .75 .7 L .8 .8 L .85 .6 L .9 .8 L .95 .7; M .1 .5 L .1 .9 L .25 .9; \
             {User.Variable=0}M .78 .5 L .98 .95"
        }
        "me-fluid-power-valves.pressure-relief-2" => {
            "R .3 .55 .6 .95; R .3 .05 .6 .45; M .35 .6 L .55 .9; M .35 .1 L .55 .4; M .6 .75 L .65 .85 L .7 .65 L .75 .85 L .8 .75; M .6 .25 L .65 .35 L .7 .15 L .75 .35 L .8 .25; \
             M .25 .45 L .25 1.25; M .2 .25 L .3 .25; M .2 .75 L .3 .75"
        }
        "me-fluid-power-valves.pressure-relief-e" => {
            "R .3 .2 .7 .8; M .35 .25 L .65 .75; M .7 .5 L .78 .6 L .84 .4 L .9 .6 L .95 .5; R .05 .3 .25 .7; M .05 .3 L .25 .7; M .263 .8 L .263 1.22"
        }
        "me-fluid-power-valves.pressure-reducing" => {
            "R .25 0 .75 1; M 0 .5 L .25 .5; M .75 .5 L 1 .5; M .3 .5 L .7 .5; M .62 .58 L .7 .5 L .62 .42; M .75 .7 L .8 .8 L .85 .6 L .9 .8 L .95 .7; M .9 .5 L .9 .9 L .75 .9"
        }
        _ => "",
    }
}
