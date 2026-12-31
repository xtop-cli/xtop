use std::fs;
use std::time::{Duration, Instant};

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier};

use crate::core::addons::effect::AddonEffect;

use super::support::temp_script;

#[test]
fn effect_addon_applies_a_frame_patch() {
    let (dir, path) = temp_script(
        r#"#!/bin/sh
while IFS= read -r line; do
  id=$(printf '%s\n' "$line" | sed 's/.*"id":\([0-9]*\).*/\1/')
  printf '{"id":%s,"result":{"cells":[{"x":1,"y":0,"symbol":"X","fg":{"rgb":[255,0,0]},"bg":null,"modifiers":["Bold"]}]}}\n' "$id"
done
"#,
    );
    let mut effect = AddonEffect::new("test".to_string(), path);
    let mut buffer = Buffer::empty(Rect::new(0, 0, 2, 1));
    buffer.content[0].set_symbol("A");
    buffer.content[1].set_symbol("B");
    effect.apply(&mut buffer);
    assert_eq!(buffer.content[1].symbol(), "X");
    assert_eq!(buffer.content[1].fg, Color::Rgb(255, 0, 0));
    assert!(buffer.content[1].modifier.contains(Modifier::BOLD));
    assert_eq!(buffer.content[0].symbol(), "A");
    drop(effect);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn effect_addon_timeout_skips_the_frame_without_blocking() {
    let (dir, path) = temp_script(
        r#"#!/bin/sh
while IFS= read -r line; do sleep 5; done
"#,
    );
    let mut effect = AddonEffect::new("slow".to_string(), path);
    let mut buffer = Buffer::empty(Rect::new(0, 0, 2, 1));
    buffer.content[0].set_symbol("A");
    let before = buffer.clone();
    let started = Instant::now();
    effect.apply(&mut buffer);
    assert!(started.elapsed() < Duration::from_secs(1));
    assert_eq!(buffer, before);

    let started = Instant::now();
    effect.apply(&mut buffer);
    assert!(started.elapsed() < Duration::from_secs(1));
    assert_eq!(buffer, before);
    drop(effect);
    let _ = fs::remove_dir_all(dir);
}
