    while let Some(top) = stack.last().copied() {
        if top.power() < down_to || top == Pending::Mark {
            break;
        }
        stack.pop();
        if let Some(op) = top.op() {
            ops.push(op);
        }
    }
    // The digits as written, when they are plain; any other form (`.5`, `1e2`) as the number's own decimal.
    if literal.bytes().all(|d| d.is_ascii_digit() || d == b'.') && !literal.starts_with('.') && !literal.ends_with('.') {
    if next == Some(b'(') {
        // A call: `(` follows, maybe after white space.
            let incoming = match b {
                b'+' => Pending::Add,
                b'-' => Pending::Sub,
                b'*' => Pending::Mul,
                _ => Pending::Div,
            };
            // Left to right: an operator of the same or higher power on the stack is done first.
            }
        }
        Some(Frame::If { seen, to_else, to_end }) => {
            *seen += 1;
            match *seen {
                1 => {
        Some(Frame::Bracket) => {}
        Some(Frame::Call { func, arity, seen }) => {
            if seen + 1 != arity {
        return broken();
    }
    // The translation nests more than the source (see `MOST_NESTING`): a formula the formula crate would not read back is not written.
