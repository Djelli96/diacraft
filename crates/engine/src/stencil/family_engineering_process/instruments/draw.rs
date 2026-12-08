//! The figures, in the family's drawing words (`kit.rs`): DiaCraft's own drawings from each master's M18,
//! never a tracing. The signal lines are DiaCraft's routed connector and draw no figure of their own; the pattern pieces draw one repeat of each line's marks.

/// The instrument bubble filling a square box.
const BUBBLE: &str = "C .5 .5 .5";
/// A bubble with its level line across the middle (a main panel).
const BUBBLE_LINE: &str = "C .5 .5 .5; M 0 .5 L 1 .5";

/// The figure of master `id` in the family's drawing words; "" for a master of another stencil.
pub(in crate::stencil) fn figure(id: &str) -> &'static str {
    match id {
        "pe-instruments.indicator" => BUBBLE,
        "pe-instruments.indicator-2" => BUBBLE_LINE,
        "pe-instruments.dashed-mid-line" => {
            "C .5 .5 .5; M .02 .5 L .14 .5; M .22 .5 L .36 .5; M .44 .5 L .58 .5; M .66 .5 L .8 .5; M .88 .5 L .98 .5"
        }
        "pe-instruments.steam-traced" => "C .5 .5 .5; M .06 .06 A .16 .06 .11 .1 A .26 .06 .21 .02 A .36 .06 .31 .1",
        "pe-instruments.level-meter" => "C .5 .5 .5; M .5 1 L .5 1.25 L 1.25 1.25 L 1.25 1.5; M .5 0 L .5 -.25 L 1.25 -.25 L 1.25 -.5",
        "pe-instruments.double" => "C .25 .5 .25; C .75 .5 .25",
        "pe-instruments.light" => {
            "C .5 .5 .4; M .5 .92 L .5 1; M .5 .08 L .5 0; M .08 .5 L 0 .5; M .92 .5 L 1 .5; M .8 .8 L .86 .86; M .2 .2 L .14 .14; M .2 .8 L .14 .86; M .8 .2 L .86 .14"
        }
        "pe-instruments.crt" => "R 0 0 1 1; ~C .5 .5 .5",
        "pe-instruments.crt-2" => "R 0 0 1 1; ~C .5 .5 .5; M 0 .5 L 1 .5",
        "pe-instruments.plc" => "R 0 0 1 1; ~G .5 0 1 .5 .5 1 0 .5",
        "pe-instruments.plc-2" => "R 0 0 1 1; ~G .5 0 1 .5 .5 1 0 .5; M 0 .5 L 1 .5",
        "pe-instruments.computer" => "G .25 .067 .75 .067 1 .5 .75 .933 .25 .933 0 .5",
        "pe-instruments.computer-2" => "G .25 .067 .75 .067 1 .5 .75 .933 .25 .933 0 .5; M 0 .5 L 1 .5",
        // A bubble on the left on its stem, with the kind's mark to its right.
        "pe-instruments.pressure-gauges" => "C .25 .5 .25; M .5 .5 L .62 .5; ~C .78 .5 .14; M .78 .5 L .86 .64",
        "pe-instruments.thermometers" => "C .25 .5 .25; M .5 .5 L .62 .5; ~R .74 .3 .82 .9; ~C .78 .22 .06",
        "pe-instruments.flowmeters" => "M 0 .5 L .3 .5; R .3 .2 .7 .8; M .7 .5 L 1 .5; M .38 .5 L .62 .5; M .56 .6 L .62 .5 L .56 .4",
        "pe-instruments.level-meters" => "C .25 .5 .25; M .5 .5 L .62 .5; ~R .7 .1 .9 .9; M .7 .45 L .9 .45",
        "pe-instruments.indicator-recorder" => "C .25 .5 .25; M .5 .5 L .62 .5; ~R .66 .2 .96 .8; M .7 .3 L .78 .55 L .84 .4 L .92 .7",
        "pe-instruments.venturi" => {
            "M -.5 1 L 0 1; G 0 .9 .4 .62 .4 .38 0 .1 1 .1 .6 .38 .6 .62 1 .9; M 1 1 L 1.5 1; {User.WithoutPressureTaps=1}M .5 .62 L .5 1"
        }
        "pe-instruments.flowmeter" => "R 0 .2 1 .8; M .2 .5 L .8 .5; M .7 .6 L .8 .5 L .7 .4",
        "pe-instruments.rotameter" => "G .2 1 .8 1 .55 0 .45 0; ~G .4 .5 .6 .5 .5 .35",
        "pe-instruments.vortex-sensor" => "R 0 0 1 1; M .5 .5 A .7 .5 .6 .6 A .3 .5 .5 .25 A .9 .5 .6 .9",
        "pe-instruments.propeller-meter" => "R 0 0 1 1; M .5 .2 L .5 .8; ~G .5 .5 .8 .62 .8 .38; ~G .5 .5 .2 .38 .2 .62",
        "pe-instruments.generic-utility" => "R 0 0 1 1",
        // A filled half is drawn hatched (the figure's fill is the shape's, white by default): the menu's choice shows one.
        "pe-instruments.converter" => {
            "R 0 0 1 1; M 0 0 L 1 1; {User.Half<>1}M 0 .25 L .75 1; {User.Half<>1}M 0 .5 L .5 1; {User.Half<>1}M 0 .75 L .25 1; \
             {User.Half<>2}M .25 0 L 1 .75; {User.Half<>2}M .5 0 L 1 .5; {User.Half<>2}M .75 0 L 1 .25"
        }
        "pe-instruments.operator-box" => {
            "R 0 0 1 1; M 0 .5 L 1 .5; {User.Half<>1}M 0 .625 L 1 .625; {User.Half<>1}M 0 .75 L 1 .75; {User.Half<>1}M 0 .875 L 1 .875; \
             {User.Half<>2}M 0 .125 L 1 .125; {User.Half<>2}M 0 .25 L 1 .25; {User.Half<>2}M 0 .375 L 1 .375"
        }
        "pe-instruments.and-gate" => "M .5 0 L 0 0 L 0 1 L .5 1 A .5 0 1 .5 Z",
        "pe-instruments.or-gate" => "M 0 0 A 0 1 .125 .5 A 1 .5 .65 .92 A 0 0 .65 .08 Z",
        "pe-instruments.not-gate" => "G 0 0 0 1 .85 .5; ~C .925 .5 .075",
        "pe-instruments.correcting-element" => "R .25 0 .75 1; M .3 .1 L .7 .9; M .58 .86 L .7 .9 L .7 .76",
        "pe-instruments.diamond" => "G .5 0 1 .5 .5 1 0 .5",
        // One repeat of each signal line's marks (the pattern pieces), along the box's middle.
        "pe-instruments.pid-signal" => "M 0 .5 L .4 .5; M .55 .5 L .7 .5; M .85 .5 L 1 .5",
        "pe-instruments.pid-data" => "M 0 .5 L .4 .5; ~C .5 .5 .05; M .6 .5 L 1 .5",
        "pe-instruments.pid-pneumatic" => "M 0 .5 L 1 .5; M .4 0 L .48 1; M .52 0 L .6 1",
        "pe-instruments.pid-pneumatic-2" => "M 0 .5 L 1 .5; M .46 0 L .54 1",
        "pe-instruments.pid-pneumatic-binary" => "M 0 .5 L 1 .5; M .36 0 L .44 1; M .48 0 L .56 1; M .64 1 L .72 0",
        "pe-instruments.pid-electric" => "M 0 .5 L .4 .5; M .6 .5 L 1 .5",
        "pe-instruments.pid-electric-2" => "M 0 .5 L .1 .5; M .3 .5 L .4 .5; M .6 .5 L .7 .5; M .9 .5 L 1 .5",
        "pe-instruments.pid-electrical-3" => "M 0 .5 L 1 .5; M .3 0 L .36 1; M .47 0 L .53 1; M .64 0 L .7 1",
        "pe-instruments.pid-electric-binary" => "M 0 .5 L .35 .5; M .65 .5 L 1 .5; M .46 1 L .54 0",
        "pe-instruments.pid-electrical-binary-2" => "M 0 .5 L .1 .5; M .3 .5 L .4 .5; M .6 .5 L .7 .5; M .9 .5 L 1 .5; M .46 1 L .54 0",
        "pe-instruments.pid-capillary-tube" => "M 0 .5 L 1 .5; M .44 0 L .56 1; M .44 1 L .56 0",
        "pe-instruments.pid-hydraulic" => "M 0 .5 L 1 .5; M .45 .5 L .45 1 L .55 1",
        "pe-instruments.pid-hydraulic-2" => "M 0 .5 L 1 .5; M .45 .5 L .45 0 L .55 0",
        "pe-instruments.pid-electromagnetic" => "M 0 .5 L .3 .5 A .45 .5 .375 .9 A .6 .5 .525 .1 A .7 .5 .65 .7 L 1 .5",
        "pe-instruments.pid-electromagnetic-2" => "M 0 .5 A .25 .5 .125 .95 A .5 .5 .375 .05 A .75 .5 .625 .95 A 1 .5 .875 .05",
        "pe-instruments.pid-heated-cooled" => "M 0 .85 L 1 .85; M 0 .15 L .2 .15; M .3 .15 L .5 .15; M .6 .15 L .8 .15; M .9 .15 L 1 .15",
        "pe-instruments.pid-heat-trace" => "M 0 .85 L 1 .85; M 0 .15 L .4 .15",
        "pe-instruments.pid-mechanical" => "M 0 .5 L .4 .5; ~C .5 .5 .05; M .6 .5 L 1 .5",
        "pe-instruments.pid-mechanical-2" => "M 0 .5 L 1 .5; M .5 0 L .5 1",
        _ => "",
    }
}
