    const MARK: &[u8] = b"<!--panic-in-ahead-->";
    if bytes.windows(MARK.len()).any(|window| window == MARK) {
        panic!("a part that holds the mark that makes the thread that parses it panic");
    }
}
