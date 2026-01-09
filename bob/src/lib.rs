fn is_yelling(message: &str) -> bool {
    message == message.to_uppercase() && message.chars().any(|c| c.is_alphabetic())
}

pub fn reply(message: &str) -> &str {
    match message.trim() {
        m if is_yelling(m) && m.ends_with('?') => "Calm down, I know what I'm doing!",
        m if m.ends_with('?') => "Sure.",
        m if is_yelling(m) => "Whoa, chill out!",
        "" => "Fine. Be that way!",
        _ => "Whatever.",
    }
}
