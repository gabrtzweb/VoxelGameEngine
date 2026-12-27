use bevy::input::{
    ButtonState,
    keyboard::{Key, KeyboardInput},
};

/// Result of applying a single `KeyboardInput` event to an editable string buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextInputOutcome {
    Unchanged,
    Modified,
    CursorMoved,
    Submitted,
    Cancelled,
}

#[inline]
fn char_to_byte_idx(s: &str, char_idx: usize) -> usize {
    s.char_indices()
        .nth(char_idx)
        .map_or(s.len(), |(byte_idx, _)| byte_idx)
}

/// Formats a text input value with a movable `|` caret when focused and hides placeholder immediately on focus.
/// Returns `(display_text, is_placeholder)`.
pub fn format_text_input_display(
    buf: &str,
    cursor: usize,
    focused: bool,
    placeholder: &str,
) -> (String, bool) {
    if focused {
        let clamped = cursor.min(buf.chars().count());
        let byte_idx = char_to_byte_idx(buf, clamped);
        (format!("{}|{}", &buf[..byte_idx], &buf[byte_idx..]), false)
    } else if buf.is_empty() {
        (placeholder.to_string(), true)
    } else {
        (buf.to_string(), false)
    }
}

/// Applies a pressed `KeyboardInput` event to `buf` using a movable character `cursor`,
/// supporting Left/Right/Home/End navigation, Backspace, Delete, Space, Enter, Escape, and Unicode text.
pub fn apply_keyboard_input_with_cursor(
    ev: &KeyboardInput,
    buf: &mut String,
    cursor: &mut usize,
    max_chars: usize,
    allow_newlines: bool,
) -> TextInputOutcome {
    apply_filtered_keyboard_input_with_cursor(
        ev,
        buf,
        cursor,
        max_chars,
        allow_newlines,
        true,
        |ch| !ch.is_control(),
    )
}

/// Filtered variant of [`apply_keyboard_input_with_cursor`].
pub fn apply_filtered_keyboard_input_with_cursor<F>(
    ev: &KeyboardInput,
    buf: &mut String,
    cursor: &mut usize,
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

    let mut char_len = buf.chars().count();
    *cursor = (*cursor).min(char_len);

    match &ev.logical_key {
        Key::ArrowLeft => {
            if *cursor > 0 {
                *cursor -= 1;
                TextInputOutcome::CursorMoved
            } else {
                TextInputOutcome::Unchanged
            }
        }
        Key::ArrowRight => {
            if *cursor < char_len {
                *cursor += 1;
                TextInputOutcome::CursorMoved
            } else {
                TextInputOutcome::Unchanged
            }
        }
        Key::Home => {
            if *cursor != 0 {
                *cursor = 0;
                TextInputOutcome::CursorMoved
            } else {
                TextInputOutcome::Unchanged
            }
        }
        Key::End => {
            if *cursor != char_len {
                *cursor = char_len;
                TextInputOutcome::CursorMoved
            } else {
                TextInputOutcome::Unchanged
            }
        }
        Key::Backspace => {
            if *cursor > 0 {
                let byte_idx = char_to_byte_idx(buf, *cursor - 1);
                buf.remove(byte_idx);
                *cursor -= 1;
                TextInputOutcome::Modified
            } else {
                TextInputOutcome::Unchanged
            }
        }
        Key::Delete => {
            if *cursor < char_len {
                let byte_idx = char_to_byte_idx(buf, *cursor);
                buf.remove(byte_idx);
                TextInputOutcome::Modified
            } else {
                TextInputOutcome::Unchanged
            }
        }
        Key::Enter => {
            if allow_newlines {
                if char_len < max_chars {
                    let byte_idx = char_to_byte_idx(buf, *cursor);
                    buf.insert(byte_idx, '\n');
                    *cursor += 1;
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
            if char_len < max_chars && (allow_leading_space || *cursor > 0 || !buf.is_empty()) {
                let byte_idx = char_to_byte_idx(buf, *cursor);
                buf.insert(byte_idx, ' ');
                *cursor += 1;
                TextInputOutcome::Modified
            } else {
                TextInputOutcome::Unchanged
            }
        }
        Key::Character(s) => {
            let mut modified = false;
            for ch in s.chars() {
                if char_len >= max_chars {
                    break;
                }
                if allow_char(ch) {
                    let byte_idx = char_to_byte_idx(buf, *cursor);
                    buf.insert(byte_idx, ch);
                    *cursor += 1;
                    char_len += 1;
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

/// Applies a pressed `KeyboardInput` event to `buf` up to `max_chars` Unicode scalar values (end-append wrapper).
pub fn apply_keyboard_input(
    ev: &KeyboardInput,
    buf: &mut String,
    max_chars: usize,
    allow_newlines: bool,
) -> TextInputOutcome {
    let mut cursor = buf.chars().count();
    apply_keyboard_input_with_cursor(ev, buf, &mut cursor, max_chars, allow_newlines)
}

/// Variant of [`apply_keyboard_input`] allowing callers to restrict leading spaces or allowed chars.
pub fn apply_filtered_keyboard_input<F>(
    ev: &KeyboardInput,
    buf: &mut String,
    max_chars: usize,
    allow_newlines: bool,
    allow_leading_space: bool,
    allow_char: F,
) -> TextInputOutcome
where
    F: FnMut(char) -> bool,
{
    let mut cursor = buf.chars().count();
    apply_filtered_keyboard_input_with_cursor(
        ev,
        buf,
        &mut cursor,
        max_chars,
        allow_newlines,
        allow_leading_space,
        allow_char,
    )
}
