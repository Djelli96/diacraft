    if !over {
        if board.waiting.is_some_and(|(id, _)| id == key) {
            board.waiting = None;
        }
        if board.shut == Some(key) && !focused {
            board.shut = None;
        }
        return;
    }
    if i.pressed {
        board.shut = Some(key);
    }
    if blocked || board.shut == Some(key) || board.shown.is_some_and(|s| s.id == key) {
        return;
    }
    let since = match board.waiting {
        Some((id, since)) if id == key => since,
        _ => {
            board.waiting = Some((key, i.now));
            i.now
        }
    };
    let rest = (i.now - since).min(i.still);
    if rest < REST {
        wake_after(ctx, REST - rest);
        return;
    }
    board.shown = Some(Shown { id: key, at: i.now, since: pass, seen: pass, keys: false, pointer: i.pointer, control: resp.rect, area: None });
    ctx.request_repaint();
}

