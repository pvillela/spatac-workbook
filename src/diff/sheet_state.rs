//! Each tab's visibility, read from the file itself.
//!
//! umya-spreadsheet does not read the `state` attribute of a `<sheet>` element in
//! `xl/workbook.xml`, so every tab read through it looks visible and a hidden tab went unreported
//! (design 20.5).

use super::protection::{attrs, unescape};
use regex::Regex;
use std::collections::HashMap;
use std::io::Read;
use std::path::Path;
use std::sync::LazyLock;

/// The state of each tab of the `.xlsx` file at `path`, keyed by tab name: `visible`, `hidden`
/// or `veryHidden`.
pub fn sheet_states(path: &Path) -> Result<HashMap<String, String>, String> {
    let file =
        std::fs::File::open(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let mut zip =
        zip::ZipArchive::new(file).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let mut book = String::new();
    zip.by_name("xl/workbook.xml")
        .ok()
        .and_then(|mut p| p.read_to_string(&mut book).ok())
        .ok_or_else(|| format!("{} is not an .xlsx workbook", path.display()))?;
    Ok(states_in(&book))
}

fn states_in(book: &str) -> HashMap<String, String> {
    static SHEET: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"<(?:\w+:)?sheet\s[^>]*>").expect("valid pattern"));
    SHEET
        .find_iter(book)
        .filter_map(|m| {
            let a = attrs(m.as_str());
            let state = a.get("state").copied().unwrap_or("visible");
            Some((unescape(a.get("name")?), state.to_owned()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::states_in;

    #[test]
    fn states_are_read_with_visible_as_the_default() {
        let book = r#"<sheets><sheet name="A" sheetId="1" r:id="rId1"/><sheet name="B &amp; C" sheetId="2" state="hidden" r:id="rId2"/><sheet name="D" sheetId="3" state="veryHidden" r:id="rId3"/></sheets>"#;
        let s = states_in(book);
        assert_eq!(s["A"], "visible");
        assert_eq!(s["B & C"], "hidden");
        assert_eq!(s["D"], "veryHidden");
    }
}
