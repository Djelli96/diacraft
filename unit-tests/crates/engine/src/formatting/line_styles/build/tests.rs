use super::unique_id;
use crate::line_styles::END_DESIGNS;

/// Each design's `UniqueID`, as a drawing holds it: it is made from what the master holds, so a change to a number or a cell of a master changes it.
const HELD: [(&str, &str); 30] = [
    ("reed-spear", "{E3970E01-4793-4FD9-8703-3784841A65A0}"),
    ("silt-delta", "{6F0F94B5-8592-459A-A40F-81E33DF9E455}"),
    ("gull-fork", "{1CD208C8-366A-43A4-BCEC-2A83F75CF09E}"),
    ("barbed-tern", "{C121CFA7-E269-4CAC-946F-0D257F19F960}"),
    ("mica-seed", "{C6097488-4948-408D-ADAF-E636347EF3B5}"),
    ("kelp-eye", "{E19F35A9-EDBE-4C31-83B0-87259AB2D318}"),
    ("salt-pearl", "{0364AF25-17DD-44F7-AA04-D49D38450730}"),
    ("tide-halo", "{E01FC39A-BF2E-4DA4-9E7B-9707C65C4977}"),
    ("folio-stop", "{DE816A7E-EB79-44E1-B17C-B179F41380C7}"),
    ("reed-window", "{CA20FBE2-3032-4C58-8EDD-814A61A7BAD2}"),
    ("pier-gate", "{458F8E16-CBF5-4341-A9D4-E5930D14544D}"),
    ("firth-crowfoot", "{3EA4B851-A63B-4334-9A48-0CA2F8DE5E48}"),
    ("quill-barb", "{C501B0E0-1305-41B8-BAF4-86557A44577E}"),
    ("low-skeg", "{37056CD5-D4EB-4207-BB15-04E79E605C75}"),
    ("needle-twin", "{FD0E547A-5E88-44CA-A758-A576A60E660C}"),
    ("mooring-pin", "{9D69E21E-B696-47FF-B78B-3F76730FB289}"),
    ("xylem-cross", "{BB36F9EF-26CB-4054-ADEA-A95877D9A802}"),
    ("anchor-tee", "{3801BE3E-2644-4A85-A753-755EAF092B90}"),
    ("shell-crescent", "{96AC1B8E-2436-453B-9616-A302968E5669}"),
    ("slip-hook", "{C8FCF233-179D-4E19-B50A-193A9A598AEE}"),
    ("lentil-pair", "{34D48744-A24A-4F6A-8531-09BE8C9DF254}"),
    ("cove-socket", "{77ABF4BF-67B4-40E9-A510-612C2AD60182}"),
    ("bracken-fan", "{163E2472-D619-4331-84CA-CDA62E3FCD40}"),
    ("salt-lantern", "{3186C410-A5F0-4010-A8BA-280659A9AA3A}"),
    ("stair-beak", "{C290DFE9-BD93-4204-B935-42A9273CD5EE}"),
    ("twill-knot", "{F33B4E3A-362F-465F-AD6A-2E282A224084}"),
    ("harbor-cleat", "{BD6A79EE-9165-45FC-A45D-3701E1836B71}"),
    ("pebble-nest", "{9D33BC64-CF85-4EAC-AEC3-252A2E75CF36}"),
    ("furled-sail", "{EC2F33A7-2911-4143-B041-1C3C85B4136F}"),
    ("cutwater-tip", "{3BDBC76C-495F-46C1-A2EA-6512A3E3A790}"),
];

#[test]
fn every_line_end_keeps_the_unique_id_of_its_master() {
    let made: Vec<(&str, String)> = END_DESIGNS.iter().map(|d| (d.id, unique_id(d))).collect();
    let held: Vec<(&str, String)> = HELD.iter().map(|(id, unique)| (*id, (*unique).to_owned())).collect();
    assert_eq!(made, held);
}
