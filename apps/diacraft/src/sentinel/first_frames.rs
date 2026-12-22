
/// The frames that must be over before the window is ready. The window's program paints a frame after the frame's pass and before the next one begins, so the third pass
/// begins with two frames behind it, one of them painted even where the first only laid the window out.
const FRAMES_UNTIL_READY: u64 = 2;

}

impl egui::Plugin for FirstFrames {
    fn debug_name(&self) -> &'static str {
        "diacraft first frames"
    }

    fn on_begin_pass(&mut self, ui: &mut egui::Ui) {
        if ui.ctx().cumulative_frame_nr() >= FRAMES_UNTIL_READY
            && let Some(sentinel) = self.sentinel.take()
        {
            sentinel.ready();
            log::info!("the window is ready");
        }
    }

    fn on_end_pass(&mut self, ui: &mut egui::Ui) {
        // A window with nothing to redraw would draw no further frame by itself.
        if self.sentinel.is_some() {
            ui.ctx().request_repaint();
        }
    }
