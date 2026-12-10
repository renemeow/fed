pub fn sanitize(text: &str, mut filter: impl FnMut(char) -> bool) -> String {
    text.chars().filter(|&ch| !ch.is_control() || filter(ch)).collect()
}

pub fn is_next_printable(token: &str) -> Option<char> {
    let mut chars = token.chars();
    let ch = chars.next()?;
    (chars.next().is_none() && !ch.is_whitespace() && !ch.is_control()).then_some(ch)
}
