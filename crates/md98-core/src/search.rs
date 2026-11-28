//! Pure-Rust Find and Replace helpers operating on UTF-16 LF code-unit offsets
//! (1:1 aligned with Windows 98 `RichEdit 2.0` internal `CHARRANGE` indices)
//! plus legacy CP1252 helpers.

#[inline]
fn cp1252_lower(b: u8) -> u8 {
    match b {
        b'A'..=b'Z' => b + 32,
        0xC0..=0xD6 | 0xD8..=0xDE => b + 32, // Latin-1 uppercase accented
        0x8A => 0x9A,                        // Š -> š
        0x8C => 0x9C,                        // Œ -> œ
        0x8E => 0x9E,                        // Ž -> ž
        0x9F => 0xFF,                        // Ÿ -> ÿ
        _ => b,
    }
}

#[inline]
fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b >= 0xC0
}

fn matches_at(haystack: &[u8], needle: &[u8], pos: usize, match_case: bool, whole_word: bool) -> bool {
    if pos + needle.len() > haystack.len() {
        return false;
    }
    for i in 0..needle.len() {
        let a = haystack[pos + i];
        let b = needle[i];
        let eq = if match_case {
            a == b
        } else {
            cp1252_lower(a) == cp1252_lower(b)
        };
        if !eq {
            return false;
        }
    }
    if whole_word {
        if pos > 0 && is_word_byte(haystack[pos - 1]) {
            return false;
        }
        let end = pos + needle.len();
        if end < haystack.len() && is_word_byte(haystack[end]) {
            return false;
        }
    }
    true
}

/// Find the next occurrence of `needle` in `haystack` (both LF-normalized CP1252).
pub fn find_cp1252(
    haystack: &[u8],
    needle: &[u8],
    start_pos: usize,
    down: bool,
    match_case: bool,
    whole_word: bool,
) -> Option<(usize, usize)> {
    if needle.is_empty() || needle.len() > haystack.len() {
        return None;
    }
    let last_valid = haystack.len() - needle.len();

    if down {
        let start = start_pos.min(haystack.len());
        if start <= last_valid {
            for pos in start..=last_valid {
                if matches_at(haystack, needle, pos, match_case, whole_word) {
                    return Some((pos, pos + needle.len()));
                }
            }
        }
        let wrap_end = start.min(last_valid + 1);
        for pos in 0..wrap_end {
            if matches_at(haystack, needle, pos, match_case, whole_word) {
                return Some((pos, pos + needle.len()));
            }
        }
        None
    } else {
        if start_pos > 0 {
            let mut pos = (start_pos - 1).min(last_valid);
            loop {
                if matches_at(haystack, needle, pos, match_case, whole_word) {
                    return Some((pos, pos + needle.len()));
                }
                if pos == 0 {
                    break;
                }
                pos -= 1;
            }
        }
        let mut pos = last_valid;
        while pos >= start_pos {
            if matches_at(haystack, needle, pos, match_case, whole_word) {
                return Some((pos, pos + needle.len()));
            }
            if pos == 0 {
                break;
            }
            pos -= 1;
        }
        None
    }
}

#[inline]
fn utf16_lower_bmp(u: u16) -> u16 {
    if u < 0x80 {
        let b = u as u8;
        if b.is_ascii_uppercase() {
            (b + 32) as u16
        } else {
            u
        }
    } else if let Some(ch) = char::from_u32(u as u32) {
        let mut lower = ch.to_lowercase();
        let first = lower.next().unwrap_or(ch);
        if lower.next().is_none() && (first as u32) <= 0xFFFF {
            first as u16
        } else {
            u
        }
    } else {
        u
    }
}

#[inline]
fn is_word_u16(u: u16) -> bool {
    if u < 0x80 {
        let b = u as u8;
        b.is_ascii_alphanumeric() || b == b'_'
    } else if let Some(ch) = char::from_u32(u as u32) {
        ch.is_alphanumeric() || ch == '_'
    } else {
        // Surrogate half (part of supplementary codepoint)
        true
    }
}

fn matches_at_u16(
    haystack: &[u16],
    needle: &[u16],
    pos: usize,
    match_case: bool,
    whole_word: bool,
) -> bool {
    if pos + needle.len() > haystack.len() {
        return false;
    }
    for i in 0..needle.len() {
        let a = haystack[pos + i];
        let b = needle[i];
        let eq = if match_case {
            a == b
        } else {
            utf16_lower_bmp(a) == utf16_lower_bmp(b)
        };
        if !eq {
            return false;
        }
    }
    if whole_word {
        if pos > 0 && is_word_u16(haystack[pos - 1]) {
            return false;
        }
        let end = pos + needle.len();
        if end < haystack.len() && is_word_u16(haystack[end]) {
            return false;
        }
    }
    true
}

/// Find the next occurrence of `needle` in `haystack` (both LF-normalized UTF-16 code units).
///
/// Returns `Some((start_u16, end_u16))` matching `RichEdit 2.0`'s internal `CHARRANGE` 1:1.
pub fn find_utf16(
    haystack: &[u16],
    needle: &[u16],
    start_pos: usize,
    down: bool,
    match_case: bool,
    whole_word: bool,
) -> Option<(usize, usize)> {
    if needle.is_empty() || needle.len() > haystack.len() {
        return None;
    }
    let last_valid = haystack.len() - needle.len();

    if down {
        let start = start_pos.min(haystack.len());
        if start <= last_valid {
            for pos in start..=last_valid {
                if matches_at_u16(haystack, needle, pos, match_case, whole_word) {
                    return Some((pos, pos + needle.len()));
                }
            }
        }
        let wrap_end = start.min(last_valid + 1);
        for pos in 0..wrap_end {
            if matches_at_u16(haystack, needle, pos, match_case, whole_word) {
                return Some((pos, pos + needle.len()));
            }
        }
        None
    } else {
        if start_pos > 0 {
            let mut pos = (start_pos - 1).min(last_valid);
            loop {
                if matches_at_u16(haystack, needle, pos, match_case, whole_word) {
                    return Some((pos, pos + needle.len()));
                }
                if pos == 0 {
                    break;
                }
                pos -= 1;
            }
        }
        let mut pos = last_valid;
        while pos >= start_pos {
            if matches_at_u16(haystack, needle, pos, match_case, whole_word) {
                return Some((pos, pos + needle.len()));
            }
            if pos == 0 {
                break;
            }
            pos -= 1;
        }
        None
    }
}

/// Replace all occurrences of `needle` with `replacement` in UTF-8 LF text,
/// preserving all Unicode characters verbatim. Returns `(new_utf8, count)`.
pub fn replace_all_text(
    text_utf8: &str,
    needle_utf8: &str,
    replacement_utf8: &str,
    match_case: bool,
    whole_word: bool,
) -> (String, usize) {
    let hay: Vec<u16> = text_utf8.encode_utf16().collect();
    let ndl: Vec<u16> = needle_utf8.encode_utf16().collect();
    let rep: Vec<u16> = replacement_utf8.encode_utf16().collect();
    if ndl.is_empty() || ndl.len() > hay.len() {
        return (text_utf8.to_string(), 0);
    }

    let mut out = Vec::with_capacity(hay.len());
    let mut i = 0usize;
    let mut count = 0usize;
    while i < hay.len() {
        if i + ndl.len() <= hay.len() && matches_at_u16(&hay, &ndl, i, match_case, whole_word) {
            out.extend_from_slice(&rep);
            i += ndl.len();
            count += 1;
        } else {
            out.push(hay[i]);
            i += 1;
        }
    }
    if count == 0 {
        (text_utf8.to_string(), 0)
    } else {
        (String::from_utf16_lossy(&out), count)
    }
}
