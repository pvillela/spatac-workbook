//! The command line's output name and dates.

use std::path::{Path, PathBuf};

/// The output path for a source file `Spatac-<suffix>.xlsx`: `InvestmentPlan-<suffix>.xlsx` in the
/// same directory, so `Spatac-20261123b.xlsx` gives `InvestmentPlan-20261123b.xlsx`. `None` when the
/// source is not named that way.
pub fn default_output(source: &Path) -> Option<PathBuf> {
    let name = source.file_name()?.to_str()?;
    let suffix = name.strip_prefix("Spatac-")?.strip_suffix(".xlsx")?;
    if suffix.is_empty() {
        return None;
    }
    Some(source.with_file_name(format!("InvestmentPlan-{suffix}.xlsx")))
}

/// Today's date as `YYYY-MM-DD`, in the computer's own time zone: an evening run in Toronto is
/// dated that evening, not the next day as the UTC date would have it.
pub fn today() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

/// Checks a date given on the command line: `YYYY-MM-DD`, and a real day.
pub fn parse_date(text: &str) -> Result<String, String> {
    chrono::NaiveDate::parse_from_str(text, "%Y-%m-%d")
        .ok()
        .filter(|_| text.len() == 10)
        .map(|d| d.format("%Y-%m-%d").to_string())
        .ok_or_else(|| format!("{text} is not a date in the form YYYY-MM-DD"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn output_name_follows_the_source_suffix() {
        assert_eq!(
            default_output(Path::new("/x/Spatac-20261121.xlsx")),
            Some(PathBuf::from("/x/InvestmentPlan-20261121.xlsx"))
        );
        assert_eq!(
            default_output(Path::new("/x/Spatac-20261123b.xlsx")),
            Some(PathBuf::from("/x/InvestmentPlan-20261123b.xlsx"))
        );
        assert_eq!(
            default_output(Path::new("Spatac-20261121-review.xlsx")),
            Some(PathBuf::from("InvestmentPlan-20261121-review.xlsx"))
        );
        assert_eq!(default_output(Path::new("Spatac.xlsx")), None);
        assert_eq!(default_output(Path::new("Spatac-.xlsx")), None);
        assert_eq!(default_output(Path::new("Budget-20261121.xlsx")), None);
        assert_eq!(default_output(Path::new("Spatac-20261121.ods")), None);
    }

    #[test]
    fn dates_are_checked() {
        assert_eq!(parse_date("2026-11-21").as_deref(), Ok("2026-11-21"));
        assert!(parse_date("2026-02-30").is_err());
        assert!(parse_date("2026-1-5").is_err());
        assert!(parse_date("21/11/2026").is_err());
    }

    #[test]
    fn today_is_a_date() {
        let t = today();
        assert_eq!(t.len(), 10);
        assert!(t.starts_with("20"));
    }
}
