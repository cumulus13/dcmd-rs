//! clap's `short` flags are restricted to a single ASCII character — it has
//! no concept of a multi-letter, single-dash flag like `-bc` or `-nT`. The
//! original Python `argparse`-based `dcmd` didn't have that restriction, so
//! it shipped a full set of two/three-letter short flags (`-bc`, `-br`,
//! `-gb`, `-gs`, `-la`, `-lh`, `-nt`, `-nT`, `-hd`, `-sw`, `-fs`, `-fb`).
//!
//! This module restores that ergonomics by rewriting recognized short
//! aliases into their canonical `--long` form *before* argv reaches clap.
//! It runs as a plain string pass over `std::env::args()`, so it has no
//! dependency on clap's parser and can't get out of sync with it silently —
//! `cli.rs` documents each alias inline, and the round-trip is covered by
//! unit tests below.

/// `(short alias, canonical long flag)`. Single-character short flags
/// (`-W`, `-H`, `-x`, `-y`, `-c`, `-f`, `-l`, `-t`, `-T`, `-M`, `-m`, `-r`,
/// `-F`, `-s`, `-d`) are already handled natively by clap and don't need an
/// entry here.
const SHORT_ALIASES: &[(&str, &str)] = &[
    ("-gb", "--get-buffer"),
    ("-bc", "--buffer-column"),
    ("-br", "--buffer-row"),
    ("-fs", "--font-size"),
    ("-fb", "--font-bold"),
    ("-lh", "--list-window-hide"),
    ("-la", "--list-all-window"),
    ("-nt", "--not-always-top"),
    ("-nT", "--not-always-top-this"),
    ("-gS", "--get-screensize"),
    ("-gs", "--get-current-size"),
    ("-hd", "--hide"),
    ("-sw", "--show"),
];

/// Rewrites any argv token that exactly matches a known short alias (or
/// uses its `=value` form, e.g. `-bc=200`) into the corresponding long
/// flag. Every other token — including option *values* like the `200` in
/// `-bc 200` — passes through untouched.
pub fn expand(args: Vec<String>) -> Vec<String> {
    args.into_iter()
        .map(|arg| {
            for (short, long) in SHORT_ALIASES {
                if arg == *short {
                    return (*long).to_string();
                }
                if let Some(value) = arg.strip_prefix(&format!("{short}=")) {
                    return format!("{long}={value}");
                }
            }
            arg
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn rewrites_known_alias_with_separate_value() {
        let out = expand(v(&["dcmd", "-bc", "1200"]));
        assert_eq!(out, v(&["dcmd", "--buffer-column", "1200"]));
    }

    #[test]
    fn rewrites_known_alias_with_equals_value() {
        let out = expand(v(&["dcmd", "-bc=1200"]));
        assert_eq!(out, v(&["dcmd", "--buffer-column=1200"]));
    }

    #[test]
    fn leaves_unknown_and_value_tokens_untouched() {
        let out = expand(v(&["dcmd", "-l", "notepad", "--font", "Consolas"]));
        assert_eq!(out, v(&["dcmd", "-l", "notepad", "--font", "Consolas"]));
    }

    #[test]
    fn case_sensitive_aliases_stay_distinct() {
        // -nt (not-always-top, takes a name) vs -nT (not-always-top-this, flag)
        assert_eq!(expand(v(&["-nt", "chrome"])), v(&["--not-always-top", "chrome"]));
        assert_eq!(expand(v(&["-nT"])), v(&["--not-always-top-this"]));
        // -gs (get-current-size) vs -gS (get-screensize)
        assert_eq!(expand(v(&["-gs"])), v(&["--get-current-size"]));
        assert_eq!(expand(v(&["-gS"])), v(&["--get-screensize"]));
    }
}
