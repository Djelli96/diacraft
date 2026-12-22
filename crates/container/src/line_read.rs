    /// The input has ended.
    End,
    /// A line is in the buffer, without its line ending. `ended`: it had one, and was not cut off by the end of the input.
    Line { ended: bool },
    /// The line is longer than the limit. `rest_unread`: its end has not been read yet (see [`skip_line`]).
    TooLong { rest_unread: bool },
}

/// Reads one line into `buf` (the `\n`, and a `\r` before it, taken off): at most `max` bytes of it, and no more
/// than `max` plus its line ending is ever buffered however long the line is.
    buf.clear();
    // A line within the limit is at most `max` bytes and `\r\n`; one byte more shows a line over it.
    let limit = u64::try_from(max).unwrap_or(u64::MAX).saturating_add(3);
    let n = io::Read::take(&mut *input, limit).read_until(b'\n', buf)?;
    if n == 0 {
        return Ok(Next::End);
    }
    let ended = buf.last() == Some(&b'\n');
    if ended {
        buf.pop();
        if buf.last() == Some(&b'\r') {
            buf.pop();
        }
    }
    if buf.len() > max {
        // Unread: no line ending yet, and the input did not end (the limit, not the input, stopped the read).
        return Ok(Next::TooLong { rest_unread: !ended && u64::try_from(n).is_ok_and(|n| n == limit) });
    }
    Ok(Next::Line { ended })
}

/// Reads and drops the rest of a line, a buffer at a time.
    loop {
        let (used, done) = match input.fill_buf() {
            Ok([]) => return Ok(()),
            Ok(chunk) => match chunk.iter().position(|&b| b == b'\n') {
                Some(end) => (end.saturating_add(1), true),
                None => (chunk.len(), false),
            },
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        };
        input.consume(used);
        if done {
            return Ok(());
        }
    }
}

