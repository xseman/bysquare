//! Diacritic removal matching the TypeScript and Go implementations.

fn deburred_letter(ch: char) -> Option<&'static str> {
    match ch {
        '\u{00c0}'..='\u{00c5}' | '\u{0100}' | '\u{0102}' | '\u{0104}' => Some("A"),
        '\u{00e0}'..='\u{00e5}' | '\u{0101}' | '\u{0103}' | '\u{0105}' => Some("a"),
        '\u{00c7}' | '\u{0106}' | '\u{0108}' | '\u{010a}' | '\u{010c}' => Some("C"),
        '\u{00e7}' | '\u{0107}' | '\u{0109}' | '\u{010b}' | '\u{010d}' => Some("c"),
        '\u{00d0}' | '\u{010e}' | '\u{0110}' => Some("D"),
        '\u{00f0}' | '\u{010f}' | '\u{0111}' => Some("d"),
        '\u{00c8}'..='\u{00cb}'
        | '\u{0112}'
        | '\u{0114}'
        | '\u{0116}'
        | '\u{0118}'
        | '\u{011a}' => Some("E"),
        '\u{00e8}'..='\u{00eb}'
        | '\u{0113}'
        | '\u{0115}'
        | '\u{0117}'
        | '\u{0119}'
        | '\u{011b}' => Some("e"),
        '\u{011c}' | '\u{011e}' | '\u{0120}' | '\u{0122}' => Some("G"),
        '\u{011d}' | '\u{011f}' | '\u{0121}' | '\u{0123}' => Some("g"),
        '\u{0124}' | '\u{0126}' => Some("H"),
        '\u{0125}' | '\u{0127}' => Some("h"),
        '\u{00cc}'..='\u{00cf}'
        | '\u{0128}'
        | '\u{012a}'
        | '\u{012c}'
        | '\u{012e}'
        | '\u{0130}' => Some("I"),
        '\u{00ec}'..='\u{00ef}'
        | '\u{0129}'
        | '\u{012b}'
        | '\u{012d}'
        | '\u{012f}'
        | '\u{0131}' => Some("i"),
        '\u{0134}' => Some("J"),
        '\u{0135}' => Some("j"),
        '\u{0136}' => Some("K"),
        '\u{0137}' | '\u{0138}' => Some("k"),
        '\u{0139}' | '\u{013b}' | '\u{013d}' | '\u{013f}' | '\u{0141}' => Some("L"),
        '\u{013a}' | '\u{013c}' | '\u{013e}' | '\u{0140}' | '\u{0142}' => Some("l"),
        '\u{00d1}' | '\u{0143}' | '\u{0145}' | '\u{0147}' | '\u{014a}' => Some("N"),
        '\u{00f1}' | '\u{0144}' | '\u{0146}' | '\u{0148}' | '\u{014b}' => Some("n"),
        '\u{00d2}'..='\u{00d6}' | '\u{00d8}' | '\u{014c}' | '\u{014e}' | '\u{0150}' => Some("O"),
        '\u{00f2}'..='\u{00f6}' | '\u{00f8}' | '\u{014d}' | '\u{014f}' | '\u{0151}' => Some("o"),
        '\u{0154}' | '\u{0156}' | '\u{0158}' => Some("R"),
        '\u{0155}' | '\u{0157}' | '\u{0159}' => Some("r"),
        '\u{015a}' | '\u{015c}' | '\u{015e}' | '\u{0160}' => Some("S"),
        '\u{015b}' | '\u{015d}' | '\u{015f}' | '\u{0161}' => Some("s"),
        '\u{0162}' | '\u{0164}' | '\u{0166}' => Some("T"),
        '\u{0163}' | '\u{0165}' | '\u{0167}' => Some("t"),
        '\u{00d9}'..='\u{00dc}'
        | '\u{0168}'
        | '\u{016a}'
        | '\u{016c}'
        | '\u{016e}'
        | '\u{0170}'
        | '\u{0172}' => Some("U"),
        '\u{00f9}'..='\u{00fc}'
        | '\u{0169}'
        | '\u{016b}'
        | '\u{016d}'
        | '\u{016f}'
        | '\u{0171}'
        | '\u{0173}' => Some("u"),
        '\u{0174}' => Some("W"),
        '\u{0175}' => Some("w"),
        '\u{00dd}' | '\u{0176}' | '\u{0178}' => Some("Y"),
        '\u{00fd}' | '\u{00ff}' | '\u{0177}' => Some("y"),
        '\u{0179}' | '\u{017b}' | '\u{017d}' => Some("Z"),
        '\u{017a}' | '\u{017c}' | '\u{017e}' => Some("z"),
        '\u{00c6}' => Some("Ae"),
        '\u{00e6}' => Some("ae"),
        '\u{00de}' => Some("Th"),
        '\u{00fe}' => Some("th"),
        '\u{00df}' | '\u{017f}' => Some("ss"),
        '\u{0132}' => Some("IJ"),
        '\u{0133}' => Some("ij"),
        '\u{0152}' => Some("Oe"),
        '\u{0153}' => Some("oe"),
        '\u{0149}' => Some("'n"),
        _ => None,
    }
}

fn is_combining_mark(ch: char) -> bool {
    matches!(
        ch,
        '\u{0300}'..='\u{036f}' | '\u{fe20}'..='\u{fe23}' | '\u{20d0}'..='\u{20f0}'
    )
}

/// Removes diacritics from `s` by mapping precomposed Latin characters to
/// basic ASCII letters and stripping combining diacritical marks.
pub fn deburr(s: &str) -> String {
    let mut result = String::with_capacity(s.len());

    for ch in s.chars() {
        if let Some(replacement) = deburred_letter(ch) {
            result.push_str(replacement);
        } else if !is_combining_mark(ch) {
            result.push(ch);
        }
    }

    result
}
