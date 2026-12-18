//! Who this app is: the product name and where it lives. Atelier Quill is built on VectorCraft
//! (storytold/vectorcraft, MIT OR Apache-2.0). The code keeps its upstream names (crates, command
//! ids, the `.vectorcraft` format) so upstream work keeps merging cleanly; only what a person sees
//! is renamed, through the constants here and the catalog rewrite in [`rewrite`]. The places that
//! carry the name outside this crate are listed in `docs/brand.md`.

/// The product name as shown in the title bar, menus, dialogs and the start screen.
pub const PRODUCT: &str = "Atelier Quill";
/// The short name, for places where the suite name is already in view.
pub const SHORT: &str = "Quill";
/// The suite this app belongs to.
pub const SUITE: &str = "Atelier";
/// Who makes it.
pub const VENDOR: &str = "Aetherion Nation";
/// The upstream project this app is built on, as named in its own strings and catalogs.
pub const UPSTREAM: &str = "VectorCraft";
/// The upstream name as some catalogs spell it out in their own script (Hindi writes it in
/// Devanagari, two ways); [`rewrite`] replaces these too.
const UPSTREAM_SPELLED: [&str; 2] = ["वेक्टर क्रेफ्ट", "वेक्टर क्राफ्ट"];

/// Rewrites an upstream string so it names this product. Applied to every translation catalog
/// entry as it is read, so the UI follows the brand in every language without editing the
/// catalogs (which would make every upstream catalog change a merge conflict).
pub fn rewrite(s: &str) -> String {
    // "a VectorCraft file" reads "an Atelier Quill file".
    let s = s.replace(&format!(" a {UPSTREAM}"), &format!(" an {PRODUCT}")).replace(UPSTREAM, PRODUCT);
    UPSTREAM_SPELLED.iter().fold(s, |s, spelled| s.replace(spelled, PRODUCT))
}

/// Like [`rewrite`], borrowing when there is nothing to change (the common case).
pub fn rewrite_cow(s: &str) -> std::borrow::Cow<'_, str> {
    if s.contains(UPSTREAM) || UPSTREAM_SPELLED.iter().any(|w| s.contains(w)) {
        std::borrow::Cow::Owned(rewrite(s))
    } else {
        std::borrow::Cow::Borrowed(s)
    }
}

/// Upstream strings the brand layer retires: anything naming the upstream community and site.
/// Their UI strings are replaced by ours (`i18n/brand.tsv`), so their catalog rows are skipped
/// on load; keeping them would leave translations for strings nothing shows.
pub fn retired(s: &str) -> bool {
    ["ArtCraft", "Discord", "getartcraft", "discord.gg"].iter().any(|w| s.contains(w))
}

/// Our own UI strings, with their translations: `i18n/brand.tsv`. The catalogs are upstream
/// files, so our strings live beside them and are added to each language's catalog as it loads.
/// The file's `product` line is the rename [`rewrite`] applies; a test keeps it equal to
/// [`PRODUCT`].
const BRAND_TSV: &str = include_str!("i18n/brand.tsv");

/// `(code, source, translation)` for every line of `brand.tsv` (the `product` line included).
fn brand_lines() -> impl Iterator<Item = (&'static str, &'static str, &'static str)> {
    BRAND_TSV.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')).filter_map(|l| {
        let mut cols = l.split('\t');
        match (cols.next(), cols.next(), cols.next(), cols.next()) {
            (Some(code), Some(src), Some(tr), None) if !src.is_empty() && !tr.is_empty() => Some((code, src, tr)),
            _ => None,
        }
    })
}

/// The brand strings for a language (English for a language the file does not cover).
pub fn strings(code: &str) -> Vec<(&'static str, &'static str)> {
    let of = |c: &str| brand_lines().filter(|(l, _, _)| *l == c).map(|(_, s, t)| (s, t)).collect::<Vec<_>>();
    let own = of(code);
    if own.is_empty() { of("en") } else { own }
}

/// One embedded catalog (craft-i18n's format: context, source, translation, tab separated) as this
/// app reads it: the brand strings for `code` first, so they win over any upstream row with the
/// same key, then the upstream rows with [`rewrite`] applied, leaving out the rows [`retired`]
/// names (the upstream community links, replaced by ours).
pub fn branded_catalog(code: &str, upstream: &str) -> String {
    let upstream = upstream.strip_prefix('\u{feff}').unwrap_or(upstream);
    let escape = |s: &str| s.replace('\\', "\\\\").replace('\n', "\\n").replace('\t', "\\t");
    let mut out = String::with_capacity(upstream.len() + 1024);
    let ours: Vec<String> = strings(code).iter().map(|(src, _)| escape(src)).collect();
    for (src, tr) in strings(code) {
        out.push('\t');
        out.push_str(&escape(src));
        out.push('\t');
        out.push_str(&escape(tr));
        out.push('\n');
    }
    for line in upstream.lines() {
        let line = rewrite(line);
        let mut cols = line.split('\t');
        let (ctx, src) = (cols.next().unwrap_or_default(), cols.next());
        // An upstream community link, or a row for a key that is ours: left out, ours stands.
        if !line.starts_with('#') && src.is_some_and(|src| retired(src) || (ctx.is_empty() && ours.iter().any(|o| o == src))) {
            continue;
        }
        out.push_str(&line);
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_upstream_name_is_rewritten_wherever_it_appears() {
        assert_eq!(rewrite("About VectorCraft"), "About Atelier Quill");
        assert_eq!(rewrite("VectorCraft — VectorCraft"), "Atelier Quill — Atelier Quill");
        assert_eq!(rewrite("Illustrator"), "Illustrator");
        assert_eq!(rewrite("DrawCraft"), "DrawCraft");
        assert_eq!(rewrite("not a VectorCraft file"), "not an Atelier Quill file");
        assert_eq!(rewrite("वेक्टर क्रेफ्ट अपडेट"), "Atelier Quill अपडेट");
        assert_eq!(rewrite("वेक्टर क्राफ्ट टेम्पलेट"), "Atelier Quill टेम्पलेट");
        assert_eq!(rewrite("ग्रेडिएंट वेक्टर"), "ग्रेडिएंट वेक्टर");
        assert!(retired("Join Our Discord") && retired("ArtCraft Website") && retired("VectorCraft on getartcraft.com"));
        assert!(!retired("Join the Nation") && !retired("Save As…"));
    }

    #[test]
    fn the_names_hang_together() {
        assert!(PRODUCT.starts_with(SUITE));
        assert!(PRODUCT.ends_with(SHORT));
        assert_ne!(PRODUCT, UPSTREAM);
    }

    #[test]
    fn the_product_line_matches_the_constants() {
        let product = brand_lines().find(|(code, _, _)| *code == "product");
        assert_eq!(product, Some(("product", UPSTREAM, PRODUCT)));
    }

    #[test]
    fn every_line_parses_and_every_language_covers_the_english_set() {
        let lines = BRAND_TSV.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')).count();
        assert_eq!(lines, brand_lines().count(), "every non-comment line of brand.tsv has three columns");
        let en: Vec<&str> = strings("en").iter().map(|(k, _)| *k).collect();
        assert!(en.len() >= 4);
        let codes: std::collections::BTreeSet<&str> = brand_lines().map(|(c, _, _)| c).filter(|c| *c != "product" && *c != "en").collect();
        assert!(codes.len() >= 11, "{codes:?}");
        for code in codes {
            let keys: Vec<&str> = strings(code).iter().map(|(k, _)| *k).collect();
            assert_eq!(keys, en, "{code}");
            for (k, v) in strings(code) {
                assert_eq!(v.matches('…').count(), k.matches('…').count(), "{code}: {k:?} -> {v:?}");
            }
        }
        assert_eq!(strings("xx"), strings("en"));
    }
}
