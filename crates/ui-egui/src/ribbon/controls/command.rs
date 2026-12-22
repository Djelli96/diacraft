    // A command that needs a file (`file.export` takes a path) asks for one with the native dialog first, as the File view does.
    if command == "orgchart.import" {
    // Paste in the context menu goes where the right click was; from the ribbon and the keys the copies land a step from the originals.
    if matches!(ctl.id, "CanvasPaste" | "ConnectorPaste" | "CanvasPasteSpecial")
    // A box of the ShapeSheet window's View group sends the other way from how it is; the right-click row opens the sheet of the shape under the click, or the page's.
    if command == "window.sheetView" {
    }
    // Edit Text in the shape's or a connector's menu opens the text of the shape right-clicked, and Show Linked Row goes to that shape's row.
    if names_the_shape_clicked(ctl) {
    // Auto Size is a toggle of the page on view: the control sends the state it is not in.
    if ctl.press == Press::AutoSize {
    }
    // The Insert tab's Pages group works on the page on view (`page_tabs.rs`), New Page's own part as its Blank Page does; Background Page... opens Page Setup with the parameters it carries.
    if matches!(ctl.id, "BlankPageInsertMenu" | "BlankPageInsert" | "DuplicateThisPage" | "InsertPage") {
    // Apply Theme to New Shapes is the person's setting: the box sends the state it is not in.
    if command == "theme.apply_to_new_shapes" {
    }
    // The Design tab's connector and theme commands name the page on view, and a style the connectors selected (`ribbon/design.rs`).
    // So is a check box of a Snap & Glue option (Dynamic Grid): it sends `snap.set` with the option the other way from how the document has it.
    if ctl.kind == Kind::Check && command == "snap.set" {
