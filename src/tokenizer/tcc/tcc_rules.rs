// SPDX-FileCopyrightText: 2024-2026 PyThaiNLP Project
// SPDX-License-Identifier: Apache-2.0

/**
 * Rules for TCC (Thai Character Cluster) tokenization.
 *
 * Patterns are written directly as native Unicode regular expressions and
 * compiled with `regex::Regex`. The legacy four-byte encoded patterns and
 * the `custom_regex` conversion layer have been removed.
 */
use lazy_static::lazy_static;
use regex::Regex;

// Pattern shorthand substitutions:
//   c → [ก-ฮ]        (Thai consonant)
//   t → [่-๋]?       (optional tone mark)
//   k → (cc?[dิ]?[์])? (optional final consonant group, d = [ุู])
//   d → [ุู]
pub fn replace_tcc_symbol(tcc_pattern: &str) -> String {
    tcc_pattern
        .replace('k', "(cc?[dิ]?[์])?")
        .replace('c', "[ก-ฮ]")
        .replace('t', "[่-๋]?")
        .replace('d', &"อูอุ".replace('อ', ""))
}

lazy_static! {
    pub static ref NON_LOOKAHEAD_TCC: Regex = Regex::new(
        &[
            r"^เc็ck",
            r"^เcctาะk",
            r"^เccีtยะk",
            r"^เccีtย(?:cc?[dิ]?[์]|[เ-ไก-ฮ]|\n?$)", // เccีtย(?=[เ-ไก-ฮ]|$)k
            r"^เcc็ck",
            r"^เcิc์ck",
            r"^เcิtck",
            r"^เcีtยะ?k",
            r"^เcืtอะ?k",
            r"^เc[ิีุู]tย(?:cc?[dิ]?[์]|[เ-ไก-ฮ]|\n?$)", // เc[ิีุู]tย(?=[เ-ไก-ฮ]|$)k
            r"^เctา?ะ?k",
            r"^cัtวะk",
            r"^c[ัื]tc[ุิะ]?k",
            r"^c[ิุู]์",
            r"^c[ะ-ู]tk",
            r"^cรรc์",
            r"^c็",
            r"^ct[ะาำ]?k",
            r"^ck",
            r"^แc็c",
            r"^แcc์",
            r"^แctะ",
            r"^แcc็c",
            r"^แccc์",
            r"^โctะ",
            r"^[เ-ไ]ct",
            r"^ก็",
            r"^อึ",
            r"^หึ",
        ]
        .map(replace_tcc_symbol)
        .join("|")
    )
    .expect("tcc_rules: NON_LOOKAHEAD_TCC must be a valid static regex");

    /// Matches a TCC whose last char is the look-ahead char, which the tokenizer trims off.
    pub static ref LOOKAHEAD_TCC: Regex = Regex::new(
        &[r"^เccีtย[เ-ไก-ฮ\n]$", r"^เc[ิีุู]tย[เ-ไก-ฮ\n]$"]
            .map(replace_tcc_symbol)
            .join("|")
    )
    .expect("tcc_rules: LOOKAHEAD_TCC must be a valid static regex");
}

// ---------------------------------------------------------------------------
// Unit tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tcc_regex_compile() {
        // Verify that the compiled regexes can match expected Thai clusters.
        // เc็c pattern
        assert!(NON_LOOKAHEAD_TCC.is_match("เก็ก"));
        // cัtวะ pattern
        assert!(NON_LOOKAHEAD_TCC.is_match("กัวะ"));
        // Simple consonant
        assert!(NON_LOOKAHEAD_TCC.is_match("ก"));
    }

    #[test]
    fn tcc_lookahead_compile() {
        // Look-ahead patterns should match when followed by another Thai char.
        assert!(LOOKAHEAD_TCC.is_match("เกียก"));
    }
}
