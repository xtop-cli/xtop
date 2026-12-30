use ratatui::style::Modifier;

const MODIFIERS: [(Modifier, &str); 6] = [
    (Modifier::BOLD, "Bold"),
    (Modifier::DIM, "Dim"),
    (Modifier::ITALIC, "Italic"),
    (Modifier::UNDERLINED, "Underlined"),
    (Modifier::REVERSED, "Reversed"),
    (Modifier::CROSSED_OUT, "CrossedOut"),
];

pub(super) fn effect_modifiers(modifier: Modifier) -> Vec<String> {
    MODIFIERS
        .iter()
        .filter(|(flag, _)| modifier.contains(*flag))
        .map(|(_, name)| (*name).to_string())
        .collect()
}

pub(super) fn ratatui_modifier(name: &str) -> Modifier {
    MODIFIERS
        .iter()
        .find(|(_, candidate)| candidate.eq_ignore_ascii_case(name))
        .map(|(flag, _)| *flag)
        .unwrap_or_default()
}
