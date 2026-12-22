        // Edit Header & Footer of the Print view draws nothing while it is closed.
        self.print_header_footer_dialog(ctx, t);
        if self.ui.page_setup.dialog.is_some() {
            self.page_setup_dialog(ctx, t);
        }
        if self.ui.page_setup.reorder.is_some() {
            self.reorder_dialog(ctx, t);
        }
        if self.ui.text_dialog.is_some() {
            self.text_dialog(ctx, t);
        }
        if self.ui.snap_dialog.is_some() {
            self.snap_dialog(ctx, t);
        }
        if self.ui.zoom_dialog.is_some() {
            self.zoom_dialog(ctx, t);
        }
        if self.ui.proof.language_dialog.is_some() {
            self.language_dialog(ctx, t);
        }
        if self.web_page_card_open() {
            self.web_page_card(ctx, t);
        }
        if self.ui.reports_dialog.is_some() {
            self.reports_dialog(ctx, t);
        }
        if self.ui.compare.dialog.is_some() {
            self.compare_dialog(ctx, t);
        }
        // Refresh Data and Configure Refresh are drawn before the Data Selector, which Change Data Source opens over Configure Refresh.
        self.refresh_dialogs(ctx, t);
        if self.ui.data.is_open() {
            self.quick_import_dialog(ctx, t);
            self.data_selector_dialog(ctx, t);
        }
        if self.ui.panes.issues.box_open() {
            self.no_issues_box(ctx, t);
        }
        if self.ui.ruler_grid.is_some() {
            self.ruler_grid_dialog(ctx, t);
        }
        if self.ui.offset_dialog.is_some() {
            self.offset_dialog(ctx, t);
        }
        if self.ui.fit_dialog.is_some() {
            self.fit_curve_dialog(ctx, t);
        }
        // Before the Colors dialog, which opens over it for one of its colours and takes the keys first.
        if self.ui.theme_colours.is_some() {
            self.theme_colours_dialog(ctx, t);
        }
        // Under Edit Item, which opens over it and takes the keys first.
        if self.ui.data_graphic_edit.is_some() {
            self.data_graphic_edit_dialog(ctx, t);
        }
        if self.ui.data_graphic_item.is_some() {
            self.data_graphic_item_dialog(ctx, t);
        }
        if self.ui.colors_dialog.is_some() {
            self.colors_dialog(ctx, t);
        }
        self.relayout_dialogs(ctx, t);
        self.distribute_dialogs(ctx, t);
        self.array_dialogs(ctx, t);
        self.move_dialogs(ctx, t);
        self.layers_dialogs(ctx, t);
        self.shape_data_dialogs(ctx, t);
        self.link_data_dialogs(ctx, t);
        self.external_data_dialogs(ctx, t);
        // Not a modal: it floats over the drawing area and the window under it takes the pointer and the keys (`find_dialog.rs`).
        if self.ui.find.dialog.is_some() {
            self.find_dialog_window(ctx, t);
        }
        // Under Options and the dictionaries, which open over it and take the keys first.
        if self.ui.proof.spelling.is_some() {
            self.spelling_dialog(ctx, t);
        }
        if self.ui.options_dialog.is_some() {
            self.options_dialog(ctx, t);
        }
        if self.ui.proof.dictionaries.is_some() {
            self.custom_dictionaries_dialog(ctx, t);
        }
        if self.ui.select_by_type.is_some() {
            self.select_by_type_dialog(ctx, t);
        }
        if self.ui.protection.is_some() {
            self.protection_dialog(ctx, t);
        }
        // Draws nothing while it is closed.
        self.behavior_dialog(ctx, t);
        if self.ui.callout_fields.is_some() {
            self.callout_fields_dialog(ctx, t);
        }
        if self.ui.schedule_dialog.is_some() {
            self.schedule_dialog(ctx, t);
        }
        if self.ui.repeat_plants.is_some() {
            self.repeat_plants_dialog(ctx, t);
        }
        if self.ui.org_arrange.is_some() {
            self.org_arrange_dialog(ctx, t);
        }
        self.insert_dialogs(ctx, t);
        // The cards of the ShapeSheet window: Insert Section and Edit Formula (`sheet/cards.rs`).
        self.sheet_cards(ctx, t);
        if self.ui.licenses.is_some() {
            self.licenses_window(ctx, t);
        }
