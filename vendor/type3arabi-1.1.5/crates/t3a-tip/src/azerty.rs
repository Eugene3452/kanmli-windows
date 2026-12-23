//! French AZERTY layout helpers for Arabizi typing.
//!
//! Matches Kanmli's macOS digit-row behavior (`app/Sources/Composer.swift`):
//! - Without Shift on a French AZERTY layout, the keys of `2 3 5 6 7 8 9` produce the digits
//!   Arabizi uses (at the start of a word and inside one).
//! - With Shift, those same keys produce the layout's unshifted characters (`é " ( - è _ ç`),
//!   so they remain easy to type while Kanmli is active.
//! - The keys of `1` (`&`) and `0` (`à`) keep their characters except inside an all-digit number.
//! - The key of `4` stays `'` (apostrophe for `3'`, `7'`), except inside a number of two or more
//!   digits or after a digit other than `3` and `7`.
//! - AltGr combinations always pass through unchanged (`~ # { [ | \` \ ^ @ ] }`).

/// ISO/PC-105 French AZERTY fallback map by scan code: (scan, normal, shifted).
/// Used when the user explicitly selects French AZERTY and no French HKL is loaded.
const AZERTY_FALLBACK: [(u8, char, char); 47] = [
    (0x02, '&', '1'),
    (0x03, 'é', '2'),
    (0x04, '"', '3'),
    (0x05, '\'', '4'),
    (0x06, '(', '5'),
    (0x07, '-', '6'),
    (0x08, 'è', '7'),
    (0x09, '_', '8'),
    (0x0A, 'ç', '9'),
    (0x0B, 'à', '0'),
    (0x0C, ')', '°'),
    (0x0D, '=', '+'),
    (0x10, 'a', 'A'),
    (0x11, 'z', 'Z'),
    (0x12, 'e', 'E'),
    (0x13, 'r', 'R'),
    (0x14, 't', 'T'),
    (0x15, 'y', 'Y'),
    (0x16, 'u', 'U'),
    (0x17, 'i', 'I'),
    (0x18, 'o', 'O'),
    (0x19, 'p', 'P'),
    (0x1A, '^', '¨'),
    (0x1B, '$', '£'),
    (0x1E, 'q', 'Q'),
    (0x1F, 's', 'S'),
    (0x20, 'd', 'D'),
    (0x21, 'f', 'F'),
    (0x22, 'g', 'G'),
    (0x23, 'h', 'H'),
    (0x24, 'j', 'J'),
    (0x25, 'k', 'K'),
    (0x26, 'l', 'L'),
    (0x27, 'm', 'M'),
    (0x28, 'ù', '%'),
    (0x29, '²', '²'),
    (0x2B, '*', 'µ'),
    (0x2C, 'w', 'W'),
    (0x2D, 'x', 'X'),
    (0x2E, 'c', 'C'),
    (0x2F, 'v', 'V'),
    (0x30, 'b', 'B'),
    (0x31, 'n', 'N'),
    (0x32, ',', '?'),
    (0x33, ';', '.'),
    (0x34, ':', '/'),
    (0x35, '!', '§'),
];

/// Physical scan code → (digit, unshifted AZERTY symbol) for the top digit row.
const DIGIT_ROW: [(u32, char, char); 10] = [
    (0x02, '1', '&'),
    (0x03, '2', 'é'),
    (0x04, '3', '"'),
    (0x05, '4', '\''),
    (0x06, '5', '('),
    (0x07, '6', '-'),
    (0x08, '7', 'è'),
    (0x09, '8', '_'),
    (0x0A, '9', 'ç'),
    (0x0B, '0', 'à'),
];

/// Translate a physical scan code using the French AZERTY fallback table.
pub fn azerty_fallback(scan: u32, shift: bool, caps: bool) -> Option<char> {
    let (_, normal, shifted) = AZERTY_FALLBACK.iter().find(|e| e.0 as u32 == scan)?;
    let upper = if normal.is_alphabetic() {
        shift ^ caps
    } else {
        shift
    };
    Some(if upper { *shifted } else { *normal })
}

/// Apply Kanmli's AZERTY digit-row rule when `enabled` and `is_azerty` are true.
/// Returns `Some(ch)` to override the layout character, or `None` to keep the normal translation.
pub fn digit_row_override(
    scan: u32,
    shift: bool,
    altgr: bool,
    enabled: bool,
    is_azerty: bool,
    buffer_raw: &str,
) -> Option<char> {
    if !enabled || !is_azerty || altgr {
        return None;
    }
    let &(_, digit, unshifted) = DIGIT_ROW.iter().find(|e| e.0 == scan)?;
    let is_arabizi_digit = matches!(digit, '2' | '3' | '5' | '6' | '7' | '8' | '9');
    if shift {
        return is_arabizi_digit.then_some(unshifted);
    }
    let in_number = !buffer_raw.is_empty() && buffer_raw.chars().all(|c| c.is_ascii_digit());
    match digit {
        '1' | '0' => in_number.then_some(digit),
        '4' => {
            let last = buffer_raw.chars().last();
            let numeric_four = in_number && (buffer_raw.len() >= 2 || !matches!(last, Some('3' | '7')));
            numeric_four.then_some('4')
        }
        _ => Some(digit),
    }
}

/// Return true if a Windows primary LANGID corresponds to French (0x0C, typically AZERTY).
pub fn is_french_langid(langid: u16) -> bool {
    (langid & 0x3FF) == 0x0C
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn azerty_fallback_maps_letters_and_caps() {
        assert_eq!(azerty_fallback(0x10, false, false), Some('a'));
        assert_eq!(azerty_fallback(0x11, false, false), Some('z'));
        assert_eq!(azerty_fallback(0x1E, false, false), Some('q'));
        assert_eq!(azerty_fallback(0x27, false, false), Some('m'));
        assert_eq!(azerty_fallback(0x27, true, false), Some('M'));
        assert_eq!(azerty_fallback(0x27, false, true), Some('M'));
        assert_eq!(azerty_fallback(0x27, true, true), Some('m'));
        assert_eq!(azerty_fallback(0x2C, false, false), Some('w'));
        assert_eq!(azerty_fallback(0x32, false, false), Some(','));
        assert_eq!(azerty_fallback(0x32, true, false), Some('?'));
    }

    #[test]
    fn digit_row_gives_arabizi_digits_unshifted_and_symbols_shifted() {
        for (scan, digit, sym) in [
            (0x03, '2', 'é'),
            (0x04, '3', '"'),
            (0x06, '5', '('),
            (0x07, '6', '-'),
            (0x08, '7', 'è'),
            (0x09, '8', '_'),
            (0x0A, '9', 'ç'),
        ] {
            assert_eq!(
                digit_row_override(scan, false, false, true, true, ""),
                Some(digit)
            );
            assert_eq!(
                digit_row_override(scan, false, false, true, true, "wa"),
                Some(digit)
            );
            assert_eq!(
                digit_row_override(scan, true, false, true, true, ""),
                Some(sym)
            );
            // AltGr never overridden
            assert_eq!(digit_row_override(scan, false, true, true, true, ""), None);
            // Disabled or non-AZERTY never overridden
            assert_eq!(digit_row_override(scan, false, false, false, true, ""), None);
            assert_eq!(digit_row_override(scan, false, false, true, false, ""), None);
        }
    }

    #[test]
    fn digit_row_handles_1_0_and_4_contextually() {
        // 1 and 0 stay & / à outside numbers, digits inside numbers
        assert_eq!(digit_row_override(0x02, false, false, true, true, ""), None);
        assert_eq!(digit_row_override(0x02, false, false, true, true, "wa"), None);
        assert_eq!(digit_row_override(0x02, false, false, true, true, "20"), Some('1'));
        assert_eq!(digit_row_override(0x0B, false, false, true, true, ""), None);
        assert_eq!(digit_row_override(0x0B, false, false, true, true, "202"), Some('0'));

        // 4 stays apostrophe for 3' / 7' and at word start, becomes '4' inside numbers
        assert_eq!(digit_row_override(0x05, false, false, true, true, ""), None);
        assert_eq!(digit_row_override(0x05, false, false, true, true, "3"), None);
        assert_eq!(digit_row_override(0x05, false, false, true, true, "7"), None);
        assert_eq!(digit_row_override(0x05, false, false, true, true, "2"), Some('4'));
        assert_eq!(digit_row_override(0x05, false, false, true, true, "13"), Some('4'));
    }

    #[test]
    fn detects_french_langid() {
        assert!(is_french_langid(0x040C)); // fr-FR
        assert!(is_french_langid(0x080C)); // fr-BE
        assert!(!is_french_langid(0x0409)); // en-US
        assert!(!is_french_langid(0x0401)); // ar-SA
    }
}
