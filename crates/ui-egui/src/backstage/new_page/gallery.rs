
use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
    // The headings run along a row and wrap to the next when the window is narrow, so that none lies outside it.
    let mut x = body.left();
    let mut y = body.top() + 56.0;
    for tab in NewTab::ALL {
        let heading = tab.heading();
        let font = theme::font(size::TAB + 1.0);
        let w = text_width(ui, heading, &font);
        if x > body.left() && x + w + 8.0 > body.right() {
            x = body.left();
            y += HEADING_ROW;
        }
        let r = Rect::from_min_size(pos2(x, y), vec2(w + 8.0, 26.0));
        let enabled = tab.works();
        let resp = ui.interact(r, ui.scope_id().with(("new_heading", heading)), if enabled { Sense::click() } else { Sense::hover() });
        widgets::name_toggle(&resp, enabled, on, heading);
        let colour = if !enabled {
            t.text_disabled
        } else if on {
            t.text
        } else {
            t.text_dim
        };
        ui.painter().text(pos2(r.left() + 4.0, r.center().y), Align2::LEFT_CENTER, heading, font, colour);
        if on {
            ui.painter().hline(r.left()..=r.right(), y + 29.0, Stroke::new(2.0, t.accent));
        }
            }
        }
        x += w + 36.0;
    }
    ui.painter().hline(body.left()..=body.right(), y + 30.0, Stroke::new(1.0, t.separator));
    }
    if let Some(card) = detail.filter(|_| matches!(tab, NewTab::Featured | NewTab::Templates)) {
    // The samples have their own scroll areas: the tiles, and the information pane beside them.
    if tab == NewTab::Samples {
