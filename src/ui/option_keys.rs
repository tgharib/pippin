//! The Option (⌥) plane of the host's keyboard layout.
//!
//! The host types a keysym by finding it in its *own* layout's tables and
//! pressing that key with the modifiers of the plane it was found in, so the
//! Option and Shift+Option characters it can produce are the only way to
//! deliver Alt and Alt+Shift to the Mac. Sending the base key with Meta
//! arrives as the base plane's character instead (see [`super::keymap`]).
//!
//! The tables are transcribed from Apple's layout data as rendered by
//! [keylayout_to_xkb](https://github.com/RedBearAK/keylayout_to_xkb)
//! (`samples/.../abc_reference.md`, `us_reference.md` and
//! `canadian_reference.md`, all derived from AppleKeyboardLayouts). Keys are
//! physical positions, so a local non-US layout still finds the right cell.
//!
//! A dead-key cell is not a character but a state index, so the host's
//! reverse keysym dictionary never lands on it: sending the accent the state
//! terminates on finds the Shift+Option cell instead, and the Mac gets
//! Option+Shift. Those keys are sent as raw macOS keycodes while Alt is held
//! (see [`raw_keycode`]), which uses no table at all. The Option column here
//! is `None` for a dead key, and for any cell that holds no character.

use winit::keyboard::KeyCode;

/// `(key, Option, Shift+Option)` for one layout.
type Table = &'static [(KeyCode, Option<char>, Option<char>)];

/// `com.apple.keylayout.ABC`, `...US` and `...Canadian` share these planes;
/// the Canadian layout differs only in its base and shift planes.
const NORTH_AMERICAN: Table = &[
    // Dead: grave.
    (KeyCode::Backquote, None, Some('`')),
    (KeyCode::Digit1, Some('¡'), Some('⁄')),
    (KeyCode::Digit2, Some('™'), Some('€')),
    (KeyCode::Digit3, Some('£'), Some('‹')),
    (KeyCode::Digit4, Some('¢'), Some('›')),
    (KeyCode::Digit5, Some('∞'), Some('ﬁ')),
    (KeyCode::Digit6, Some('§'), Some('ﬂ')),
    (KeyCode::Digit7, Some('¶'), Some('‡')),
    (KeyCode::Digit8, Some('•'), Some('°')),
    (KeyCode::Digit9, Some('ª'), Some('·')),
    (KeyCode::Digit0, Some('º'), Some('‚')),
    (KeyCode::Minus, Some('–'), Some('—')),
    (KeyCode::Equal, Some('≠'), Some('±')),
    (KeyCode::KeyQ, Some('œ'), Some('Œ')),
    (KeyCode::KeyW, Some('∑'), Some('„')),
    // Dead: acute.
    (KeyCode::KeyE, None, Some('´')),
    (KeyCode::KeyR, Some('®'), Some('‰')),
    (KeyCode::KeyT, Some('†'), Some('ˇ')),
    (KeyCode::KeyY, Some('¥'), Some('Á')),
    // Dead: diaeresis.
    (KeyCode::KeyU, None, Some('¨')),
    // Dead: circumflex.
    (KeyCode::KeyI, None, Some('ˆ')),
    (KeyCode::KeyO, Some('ø'), Some('Ø')),
    (KeyCode::KeyP, Some('π'), Some('∏')),
    (KeyCode::BracketLeft, Some('“'), Some('”')),
    (KeyCode::BracketRight, Some('‘'), Some('’')),
    (KeyCode::Backslash, Some('«'), Some('»')),
    (KeyCode::KeyA, Some('å'), Some('Å')),
    (KeyCode::KeyS, Some('ß'), Some('Í')),
    (KeyCode::KeyD, Some('∂'), Some('Î')),
    (KeyCode::KeyF, Some('ƒ'), Some('Ï')),
    (KeyCode::KeyG, Some('©'), Some('˝')),
    (KeyCode::KeyH, Some('˙'), Some('Ó')),
    (KeyCode::KeyJ, Some('∆'), Some('Ô')),
    // The Shift+Option cell holds the Apple logo, a private-use code point
    // with no clean keysym.
    (KeyCode::KeyK, Some('˚'), None),
    (KeyCode::KeyL, Some('¬'), Some('Ò')),
    (KeyCode::Semicolon, Some('…'), Some('Ú')),
    (KeyCode::Quote, Some('æ'), Some('Æ')),
    (KeyCode::KeyZ, Some('Ω'), Some('¸')),
    (KeyCode::KeyX, Some('≈'), Some('˛')),
    (KeyCode::KeyC, Some('ç'), Some('Ç')),
    (KeyCode::KeyV, Some('√'), Some('◊')),
    (KeyCode::KeyB, Some('∫'), Some('ı')),
    // Dead: tilde.
    (KeyCode::KeyN, None, Some('˜')),
    (KeyCode::KeyM, Some('µ'), Some('Â')),
    (KeyCode::Comma, Some('≤'), Some('¯')),
    (KeyCode::Period, Some('≥'), Some('˘')),
    (KeyCode::Slash, Some('÷'), Some('¿')),
    (KeyCode::Space, Some('\u{a0}'), Some('\u{a0}')),
];

/// The Option and Shift+Option planes for `layout_id`, or `None` when we do
/// not bundle that layout.
fn table(layout_id: &str) -> Option<Table> {
    match layout_id {
        "com.apple.keylayout.ABC" | "com.apple.keylayout.US" | "com.apple.keylayout.Canadian" => {
            Some(NORTH_AMERICAN)
        }
        _ => None,
    }
}

/// Whether Alt can deliver Option on a host running `layout_id`.
pub fn is_supported(layout_id: &str) -> bool {
    table(layout_id).is_some()
}

/// The character `code` produces on the host when Option is held, and with
/// Shift too when `shift` is set. `None` for a layout we do not bundle, a
/// dead key (which has no character in that plane), or any other key (arrows,
/// Tab, …) that has no character there.
pub fn option_char(layout_id: &str, code: KeyCode, shift: bool) -> Option<char> {
    let table = table(layout_id)?;
    let (_, option, shift_option) = table.iter().find(|(c, _, _)| *c == code)?;
    if shift { *shift_option } else { *option }
}

/// The macOS ANSI keycode (`kVK_ANSI_*`) for the keys whose Option cell holds
/// a dead key in the bundled layouts; `None` for everything else.
///
/// A dead-key cell holds no character, so no keysym reaches it. While Alt is
/// held these keys are sent as raw keycodes instead and the host posts them
/// with the modifiers it tracks, which runs the Mac's own dead-key state
/// machine. Keycodes are physical positions, so this works under any host
/// layout, not just the bundled ones.
pub fn raw_keycode(code: KeyCode) -> Option<u16> {
    Some(match code {
        KeyCode::Backquote => 0x32, // kVK_ANSI_Grave
        KeyCode::KeyE => 0x0e,      // kVK_ANSI_E
        KeyCode::KeyU => 0x20,      // kVK_ANSI_U
        KeyCode::KeyI => 0x22,      // kVK_ANSI_I
        KeyCode::KeyN => 0x2d,      // kVK_ANSI_N
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use winit::keyboard::{Key, NamedKey, PhysicalKey};

    const ABC_ID: &str = "com.apple.keylayout.ABC";

    #[test]
    fn reads_the_option_planes() {
        assert_eq!(option_char(ABC_ID, KeyCode::Digit1, false), Some('¡'));
        assert_eq!(option_char(ABC_ID, KeyCode::Digit1, true), Some('⁄'));
        assert_eq!(option_char(ABC_ID, KeyCode::Digit2, false), Some('™'));
        assert_eq!(option_char(ABC_ID, KeyCode::KeyA, false), Some('å'));
        assert_eq!(option_char("com.apple.keylayout.US", KeyCode::Digit2, false), Some('™'));
        // The Canadian layout keeps the option planes of the U.S. one.
        assert_eq!(option_char("com.apple.keylayout.Canadian", KeyCode::Digit1, false), Some('¡'));
        assert_eq!(option_char("com.apple.keylayout.Canadian", KeyCode::KeyA, false), Some('å'));
        // Dead keys and keys without an Option character keep the base key.
        assert_eq!(option_char(ABC_ID, KeyCode::KeyE, false), None);
        assert_eq!(option_char(ABC_ID, KeyCode::Tab, false), None);
        assert_eq!(option_char("com.apple.keylayout.Swedish", KeyCode::Digit1, false), None);
    }

    #[test]
    fn dead_keys_are_sent_as_raw_keycodes() {
        for (code, vk) in [
            (KeyCode::Backquote, 0x32),
            (KeyCode::KeyE, 0x0e),
            (KeyCode::KeyU, 0x20),
            (KeyCode::KeyI, 0x22),
            (KeyCode::KeyN, 0x2d),
        ] {
            assert_eq!(raw_keycode(code), Some(vk), "{code:?}");
        }
        // The accent a dead key terminates on is also the Shift+Option cell,
        // so sending it would ask for Option+Shift; the keycode avoids that.
        // Cells that hold a character keep the keysym path.
        for code in [KeyCode::Digit1, KeyCode::KeyA, KeyCode::Space, KeyCode::Tab] {
            assert_eq!(raw_keycode(code), None, "{code:?}");
        }
    }

    #[test]
    fn alt_digit_becomes_the_option_plane_keysym() {
        let key = |c: char| Key::Character(c.to_string().into());
        let one = option_char(ABC_ID, KeyCode::Digit1, false).expect("in the table");
        // ¡ is Latin-1, so the keysym is its code point.
        assert_eq!(super::super::keymap::keysym(PhysicalKey::Code(KeyCode::Digit1), &key(one), false), Some(0x00a1));
        // ⁄ is above Latin-1 and uses the Unicode keysym range.
        let slash = option_char(ABC_ID, KeyCode::Digit1, true).expect("in the table");
        assert_eq!(
            super::super::keymap::keysym(PhysicalKey::Code(KeyCode::Digit1), &key(slash), false),
            Some(0x0100_2044)
        );
        // ´ is Latin-1; ˆ and ˜ use the Unicode keysym range.
        for (code, accent, ks) in [
            (KeyCode::KeyE, '´', 0x00b4),
            (KeyCode::KeyU, '¨', 0x00a8),
            (KeyCode::KeyI, 'ˆ', 0x0100_02c6),
            (KeyCode::KeyN, '˜', 0x0100_02dc),
        ] {
            let c = option_char(ABC_ID, code, true).expect("in the shift plane");
            assert_eq!(c, accent);
            assert_eq!(super::super::keymap::keysym(PhysicalKey::Code(code), &key(c), false), Some(ks));
        }
        // Ctrl+Shift+T keeps its shift level.
        assert_eq!(
            super::super::keymap::keysym(PhysicalKey::Code(KeyCode::KeyT), &key('T'), false),
            Some(0x54)
        );
        // Keys without a table entry are sent as before.
        assert_eq!(
            super::super::keymap::keysym(PhysicalKey::Code(KeyCode::Tab), &Key::Named(NamedKey::Tab), false),
            Some(0xff09)
        );
    }
}
