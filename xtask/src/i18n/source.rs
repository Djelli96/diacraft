enum Token {
struct TestItems {
    fn skips(&mut self, tokens: &[Token], at: usize) -> bool {
/// The tokens of `#[cfg(test)]`.
const ATTRIBUTE_TOKENS: usize = 7;

/// The names of the modules `source` declares behind `#[cfg(test)]` or `#[cfg(kani)]` (`mod name;`): their files are test code.
pub fn test_modules(source: &str) -> Vec<String> {
    let (tokens, _) = tokens(source);
    (0..tokens.len()).filter(|&at| is_test_attribute(&tokens, at)).filter_map(|at| declared_module(&tokens, at + ATTRIBUTE_TOKENS)).collect()
}

/// The name in `mod name;` at `at`, after any `pub` or `pub(crate)`.
fn declared_module(tokens: &[Token], mut at: usize) -> Option<String> {
    if tokens.get(at) == Some(&Token::Ident("pub".to_owned())) {
        at += 1;
        if tokens.get(at) == Some(&Token::Punct('(')) {
            at += tokens.get(at..)?.iter().position(|t| *t == Token::Punct(')'))? + 1;
        }
    }
    match (tokens.get(at), tokens.get(at + 1), tokens.get(at + 2)) {
        (Some(Token::Ident(word)), Some(Token::Ident(name)), Some(Token::Punct(';'))) if word == "mod" => Some(name.clone()),
        _ => None,
    }
fn tokens(source: &str) -> (Vec<Token>, Vec<(usize, String)>) {
/// The text still to read, and the line it starts on.
struct Reader<'a> {
    rest: &'a str,
    line: usize,
}

impl<'a> Reader<'a> {
    fn peek(&self) -> Option<char> {
        self.rest.chars().next()
    }

    fn advance(&mut self) -> Option<char> {
    fn take_while(&mut self, keep: impl Fn(char) -> bool) -> &'a str {
    fn block_comment(&mut self) {
    fn string(&mut self) -> String {
    fn raw_string(&mut self, name: &str) -> Option<String> {
    fn character_or_lifetime(&mut self) {
