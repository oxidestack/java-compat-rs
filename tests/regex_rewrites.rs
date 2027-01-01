//! fancy-regex rewrites some repetitions into ones that match otherwise, and 0.19 cannot be told not to: the
//! translation has to be text its optimiser leaves alone. Here every nesting and adjacency of repetitions it looks
//! for is translated and handed to that optimiser, which must return the same tree. What the patterns match is
//! checked against the JDK in `regex.rs`.

use fancy_regex::{Expr, LookAround};
use java_compat::regex::Pattern;

const ATOMS: [&str; 5] = ["a", r"\d", "(?:ab)", "(a)", "(?:a|ab)"];
const QUANTIFIERS: [&str; 14] = [
    "", "?", "*", "+", "??", "*?", "+?", "?+", "*+", "++", "{1,}", "{2,}", "{2,}?", "{0,2}",
];
const GROUPS: [(&str, &str); 7] = [
    ("(?:", ")"),
    ("(", ")"),
    ("((", "))"),
    ("(?<n>", ")"),
    ("(?>", ")"),
    ("(?:(", "))"),
    ("((?:", "))"),
];

fn check(pattern: &str) {
    let translated = Pattern::compile(pattern, 0).unwrap_or_else(|e| panic!("{pattern}: {e}"));
    let text = translated.regex().as_str();
    for text in [text.to_string(), format!(r"\A(?:{text})\z")] {
        let mut tree = Expr::parse_tree(&text).unwrap_or_else(|e| panic!("{pattern} -> {text}: {e}"));
        // The rewrite of a trailing look-ahead keeps every answer.
        if let Expr::Concat(children) = &mut tree.expr {
            children.pop_if(|c| matches!(c, Expr::LookAround(_, LookAround::LookAhead)));
        }
        let before = tree.expr.clone();
        fancy_regex::internal::optimize(&mut tree);
        assert!(tree.expr == before, "{pattern} -> {text} is rewritten");
    }
}

#[test]
fn nested_repetitions_are_left_alone() {
    for atom in ATOMS {
        for inner in QUANTIFIERS {
            for (open, close) in GROUPS {
                for outer in QUANTIFIERS {
                    check(&format!("{open}{atom}{inner}{close}{outer}"));
                    check(&format!("(?:{open}{atom}{inner}{close}?){outer}"));
                }
            }
        }
    }
}

#[test]
fn adjacent_repetitions_are_left_alone() {
    let runs = ["+", "*", "{1,}"];
    let between = [r"\.?", "b*", "(?:(x))?", "a{0,3}", "a??"];
    for atom in ATOMS {
        for first in runs {
            for middle in between {
                for last in runs {
                    let shape = format!("{atom}{first}{middle}{atom}{last}");
                    check(&shape);
                    check(&format!("{atom}{first}(?:){middle}(?i){atom}{last}"));
                    for outer in QUANTIFIERS {
                        check(&format!("(?:{shape}){outer}"));
                        check(&format!("({shape}){outer}"));
                        check(&format!("(?:{atom}{first}(?:{middle}{atom}{last})?){outer}"));
                    }
                }
            }
        }
    }
}
