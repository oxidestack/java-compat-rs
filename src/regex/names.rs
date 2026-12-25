//! Character names for `\N{name}`: what `Character.codePointOf` of JDK 21 resolves.
//!
//! Two recorded tables, both written by `src/regex/NameTable.java` from JDK 21 (Unicode 15.0): `names.txt` holds
//! the names `Character.getName` gives, sorted, with the code point `codePointOf` returns for each; `name_ranges.txt`
//! holds the code points that have no name of their own and are called `<BLOCK NAME> <HEX>` instead (private use,
//! surrogates, ideographs, Hangul syllables, ...). `codePointOf` trims, upper-cases and accepts exactly those names;
//! it knows no aliases ("LF") and no other spelling of the block form (leading zeros, underscores). Do not edit.

use std::sync::OnceLock;

static NAMES: &str = include_str!("names.txt");
static RANGES: &str = include_str!("name_ranges.txt");

/// The code point `Character.codePointOf(name)` gives, if it gives one.
pub(crate) fn code_point_of(name: &str) -> Option<u32> {
    let name = name.trim_matches(|c: char| c <= ' ').to_uppercase();
    named(&name).or_else(|| fallback(&name))
}

/// `names.txt` is `NAME<TAB>HEX` lines in byte order of the names: bisect over line starts.
fn named(name: &str) -> Option<u32> {
    let bytes = NAMES.as_bytes();
    let (mut lo, mut hi) = (0, bytes.len());
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        let start = bytes[..mid].iter().rposition(|&b| b == b'\n').map_or(0, |i| i + 1);
        let end = start + bytes[start..].iter().position(|&b| b == b'\n')?;
        let (key, hex) = NAMES[start..end].split_once('\t')?;
        match key.cmp(name) {
            std::cmp::Ordering::Equal => return u32::from_str_radix(hex, 16).ok(),
            std::cmp::Ordering::Less => lo = end + 1,
            std::cmp::Ordering::Greater => hi = start,
        }
    }
    None
}

/// `<BLOCK NAME> <HEX>` for a code point that has no name: the block of the code point and its upper-case hex digits
/// without leading zeros, as `Character.getName` spells it.
fn fallback(name: &str) -> Option<u32> {
    static RANGES_PARSED: OnceLock<Vec<(u32, u32, &'static str)>> = OnceLock::new();
    let (block, hex) = name.rsplit_once(' ')?;
    if hex.is_empty() || hex.starts_with('0') || !hex.bytes().all(|b| b.is_ascii_digit() || (b'A'..=b'F').contains(&b))
    {
        return None;
    }
    let cp = u32::from_str_radix(hex, 16).ok()?;
    let ranges = RANGES_PARSED.get_or_init(|| {
        RANGES
            .lines()
            .filter_map(|line| {
                let mut parts = line.splitn(3, ' ');
                let lo = u32::from_str_radix(parts.next()?, 16).ok()?;
                let hi = u32::from_str_radix(parts.next()?, 16).ok()?;
                Some((lo, hi, parts.next()?))
            })
            .collect()
    });
    ranges
        .iter()
        .any(|&(lo, hi, b)| (lo..=hi).contains(&cp) && b == block)
        .then_some(cp)
}
