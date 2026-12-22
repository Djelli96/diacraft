
/// How long the window waits for the host to say that it has handed over the drawing's own file. A download starts at once and a write to the file the person chose takes a moment, so 30 seconds is far
/// more than a save needs; past it the browser is not going to answer (a write that hangs, a prompt nobody sees). The wait is bounded because, until the answer, Save, Save As, Open, New and a drop
/// are held back (`save_delivery_pending`): without a bound, a host that never answers would hold them until the page is reloaded. **A save that was given up writes nothing afterwards**: the host is told
const SAVE_PATIENCE: Duration = Duration::from_secs(30);

    delivery: Delivery,
    scope: ScopeHandle,
    since: Duration,
    path: PathBuf,
        let failure = match delivery.rx.try_recv() {
            Ok(Ok(how)) => {
                self.report_delivery(delivery, how);
                ctx.request_repaint();
                return;
            }
            Ok(Err(why)) => diacraft_engine::shown(&why, 160),
            Err(std::sync::mpsc::TryRecvError::Disconnected) => "the browser gave no answer".to_owned(),
            Err(std::sync::mpsc::TryRecvError::Empty) if self.clock.now().saturating_sub(since) >= SAVE_PATIENCE => {
                // The host's receiver is let go with `delivery`: an answer that comes later has nobody to go to, and the drawing is saved again by asking again. The host is told as well, because
                // the answer it waits for may be the person's, to a question of the browser's that blocks its tab: the file is not written whenever that comes.
                if let Some(host) = &self.hosting.host {
                    host.give_up(&path);
                }
                format!("the browser did not confirm the save within {} seconds", SAVE_PATIENCE.as_secs())
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                ctx.request_repaint_after(Duration::from_millis(250));
                return;
            }
        };
    }

    pub(crate) fn save_delivery_pending(&self) -> bool {
        self.hosting.save_delivery.is_some()
    }

    }

    /// Starts a delivery of the drawing itself. Unlike an export, it keeps the drawing open and dirty until the host answers.
    pub(crate) fn hand_over_save(&mut self, ctx: &Context, path: &Path, head: &str, tail: &str) {
        let Some(host) = &self.hosting.host else { return };
        let rx = host.deliver(ctx, path);
        let delivery = Delivery { head: head.to_owned(), tail: tail.to_owned(), rx };
        self.hosting.save_delivery =
