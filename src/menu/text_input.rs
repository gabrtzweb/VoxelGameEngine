use bevy::input::{
    ButtonState,
    keyboard::{Key, KeyboardInput},
};

/// Result of applying a single `KeyboardInput` event to an editable string buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextInputOutcome {
    Unchanged,
    Modified,
    Submitted,
    Cancelled,
}

/// Applies a pressed `KeyboardInput` event to `buf` up to `max_chars` Unicode scalar values.
pub fn apply_keyboard_input(
    ev: &KeyboardInput,
    buf: &mut String,
    max_chars: usize,
    allow_newlines: bool,
) -> TextInputOutcome {
    apply_filtered_keyboard_input(ev, buf, max_chars, allow_newlines, true, |ch| {
        !ch.is_control()
    })
}

/// Variant of [`apply_keyboard_input`] allowing callers to restrict leading spaces or allowed chars.
pub fn apply_filtered_keyboard_input<F>(
    ev: &KeyboardInput,
    buf: &mut String,
    max_chars: usize,
    allow_newlines: bool,
    allow_leading_space: bool,
    mut allow_char: F,
) -> TextInputOutcome
where
    F: FnMut(char) -> bool,
{
    if ev.state != ButtonState::Pressed {
        return TextInputOutcome::Unchanged;
    }

    match &ev.logical_key {
        Key::Backspace => {
            if buf.pop().is_some() {
                TextInputOutcome::Modified
            } else {
                TextInputOutcome::Unchanged
            }
        }
        Key::Enter => {
            if allow_newlines {
                if buf.chars().count() < max_chars {
                    buf.push('\n');
                    TextInputOutcome::Modified
                } else {
                    TextInputOutcome::Unchanged
                }
            } else {
                TextInputOutcome::Submitted
            }
        }
        Key::Escape => TextInputOutcome::Cancelled,
        Key::Space => {
            if buf.chars().count() < max_chars && (allow_leading_space || !buf.is_empty()) {
                buf.push(' ');
                TextInputOutcome::Modified
            } else {
                TextInputOutcome::Unchanged
            }
        }
        Key::Character(s) => {
            let mut modified = false;
            let mut count = buf.chars().count();
            for ch in s.chars() {
                if count >= max_chars {
                    break;
                }
                if allow_char(ch) {
                    buf.push(ch);
                    count += 1;
                    modified = true;
                }
            }
            if modified {
                TextInputOutcome::Modified
            } else {
                TextInputOutcome::Unchanged
            }
        }
        _ => TextInputOutcome::Unchanged,
    }
}
