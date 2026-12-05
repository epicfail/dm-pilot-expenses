//! Record personal expenses in a plain text file, list them, sum their amounts and export them
//! as JSON.
//!
//! The data file holds one expense per line: date, amount and category separated by tabs,
//! for example `2026-03-14\t12.50\tgroceries`.

use std::ffi::OsString;
use std::fmt;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use serde::Serialize;

/// A positive amount of money, kept in cents to avoid rounding errors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Amount(u64);

impl Amount {
    /// Parses a positive amount with at most two decimals, such as `12`, `12.5` or `12,50`.
    /// Both `.` and `,` are accepted as decimal separator; thousands separators are not.
    pub fn parse(text: &str) -> Result<Amount, String> {
        let invalid = || {
            format!(
                "invalid amount '{text}': expected a positive number with at most two \
                 decimals, such as 12.50"
            )
        };
        let (units, decimals) = match text.split_once(['.', ',']) {
            Some((units, decimals)) => (units, decimals),
            None => (text, "00"),
        };
        if !is_digits(units) || !is_digits(decimals) || decimals.len() > 2 {
            return Err(invalid());
        }
        let units: u64 = units.parse().map_err(|_| invalid())?;
        let cents: u64 = format!("{decimals:0<2}").parse().map_err(|_| invalid())?;
        let total = units
            .checked_mul(100)
            .and_then(|value| value.checked_add(cents))
            .ok_or_else(invalid)?;
        if total == 0 {
            return Err(invalid());
        }
        Ok(Amount(total))
    }
}

impl fmt::Display for Amount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{:02}", self.0 / 100, self.0 % 100)
    }
}

/// A calendar date in the `YYYY-MM-DD` format.
///
/// Dates compare in calendar order, because the format has fixed width.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date(String);

impl Date {
    /// Parses an existing date in the `YYYY-MM-DD` format, such as `2026-03-14`.
    pub fn parse(text: &str) -> Result<Date, String> {
        let invalid = || {
            format!(
                "invalid date '{text}': expected an existing date in the YYYY-MM-DD format, \
                 such as 2026-03-14"
            )
        };
        let bytes = text.as_bytes();
        if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
            return Err(invalid());
        }
        let number = |part: &[u8]| -> Option<u32> {
            if !part.iter().all(u8::is_ascii_digit) {
                return None;
            }
            Some(
                part.iter()
                    .fold(0, |n, digit| n * 10 + u32::from(digit - b'0')),
            )
        };
        let (Some(year), Some(month), Some(day)) = (
            number(&bytes[0..4]),
            number(&bytes[5..7]),
            number(&bytes[8..10]),
        ) else {
            return Err(invalid());
        };
        if !(1..=12).contains(&month) || day == 0 || day > days_in_month(year, month) {
            return Err(invalid());
        }
        Ok(Date(text.to_string()))
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A calendar month in the `YYYY-MM` format.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Month(String);

impl Month {
    /// Parses a month in the `YYYY-MM` format, such as `2026-03`.
    pub fn parse(text: &str) -> Result<Month, String> {
        // A valid month followed by `-01` is a valid date, and only then.
        if text.len() != 7 || Date::parse(&format!("{text}-01")).is_err() {
            return Err(format!(
                "invalid month '{text}': expected YYYY-MM, such as 2026-03"
            ));
        }
        Ok(Month(text.to_string()))
    }

    /// Tells whether the date falls in this month.
    fn contains(&self, date: &Date) -> bool {
        date.0.starts_with(&self.0)
    }
}

/// One recorded expense.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expense {
    date: Date,
    amount: Amount,
    category: String,
}

impl Expense {
    /// Builds an expense from the text the user typed, checking every field.
    ///
    /// The category is trimmed; it must not be empty and must not contain tabs, line breaks
    /// or other control characters, which would break the data file.
    pub fn parse(amount: &str, date: &str, category: &str) -> Result<Expense, String> {
        let category = category.trim();
        if category.is_empty() {
            return Err("the category must not be empty".to_string());
        }
        if category.chars().any(char::is_control) {
            return Err(
                "the category must not contain tabs, line breaks or other control characters"
                    .to_string(),
            );
        }
        Ok(Expense {
            date: Date::parse(date)?,
            amount: Amount::parse(amount)?,
            category: category.to_string(),
        })
    }

    /// Formats the expense as a line of the data file, without the line break.
    fn to_line(&self) -> String {
        format!("{}\t{}\t{}", self.date, self.amount, self.category)
    }

    /// Reads an expense from a line of the data file.
    fn from_line(line: &str) -> Result<Expense, String> {
        let fields: Vec<&str> = line.split('\t').collect();
        match fields.as_slice() {
            [date, amount, category] => Expense::parse(amount, date, category),
            _ => Err("expected date, amount and category separated by tabs".to_string()),
        }
    }
}

impl fmt::Display for Expense {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}  {}  {}", self.date, self.amount, self.category)
    }
}

/// Chooses the data file from the environment, read through `var`.
///
/// `EXPENSES_FILE` wins when set. Otherwise the file is `dm-pilot-expenses/expenses.tsv` in
/// `XDG_DATA_HOME`, or in `HOME/.local/share` when `XDG_DATA_HOME` is not set. Empty
/// variables count as not set.
pub fn data_file(var: impl Fn(&str) -> Option<OsString>) -> Result<PathBuf, String> {
    let non_empty = |name: &str| var(name).filter(|value| !value.is_empty());
    if let Some(file) = non_empty("EXPENSES_FILE") {
        return Ok(PathBuf::from(file));
    }
    let data_home = match non_empty("XDG_DATA_HOME") {
        Some(dir) => PathBuf::from(dir),
        None => {
            let home = non_empty("HOME").ok_or(
                "cannot find the data directory: set EXPENSES_FILE to the path of the data file",
            )?;
            PathBuf::from(home).join(".local").join("share")
        }
    };
    Ok(data_home.join("dm-pilot-expenses").join("expenses.tsv"))
}

/// Appends an expense to the data file, creating the file and its directory when missing.
pub fn append(path: &Path, expense: &Expense) -> Result<(), String> {
    let error = |e: io::Error| format!("cannot write {}: {e}", path.display());
    if let Some(dir) = path.parent().filter(|dir| !dir.as_os_str().is_empty()) {
        fs::create_dir_all(dir).map_err(error)?;
    }
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(error)?;
    writeln!(file, "{}", expense.to_line()).map_err(error)
}

/// Reads all expenses from the data file. A missing file means that nothing is recorded yet.
pub fn load(path: &Path) -> Result<Vec<Expense>, String> {
    let content = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("cannot read {}: {e}", path.display())),
    };
    content
        .lines()
        .enumerate()
        .map(|(index, line)| {
            Expense::from_line(line)
                .map_err(|e| format!("{}, line {}: {e}", path.display(), index + 1))
        })
        .collect()
}

/// Formats the expenses as a table sorted by date, with amounts aligned to the right.
/// Expenses with the same date keep the order in which they were recorded.
pub fn format_list(mut expenses: Vec<Expense>) -> String {
    if expenses.is_empty() {
        return "No expenses recorded.\n".to_string();
    }
    expenses.sort_by(|a, b| a.date.cmp(&b.date));
    let width = expenses
        .iter()
        .map(|e| e.amount.to_string().len())
        .max()
        .unwrap_or(0);
    expenses
        .iter()
        .map(|e| {
            format!(
                "{}  {:>width$}  {}\n",
                e.date,
                e.amount.to_string(),
                e.category
            )
        })
        .collect()
}

/// Formats the sum of the amounts, such as `132.50`: of all expenses, or of those in `month`
/// only when it is given. The sum is `0.00` when no expense counts.
pub fn format_total(expenses: &[Expense], month: Option<&Month>) -> String {
    // Each amount fits in a u64; the sum is kept in a u128 so that it cannot overflow.
    let cents: u128 = expenses
        .iter()
        .filter(|e| month.is_none_or(|month| month.contains(&e.date)))
        .map(|e| u128::from(e.amount.0))
        .sum();
    format!("{}.{:02}\n", cents / 100, cents % 100)
}

/// One expense as `format_json` writes it. The amount is a string with two decimals, such as
/// `"12.50"`, so that it stays exact: a JSON number is often read as a floating-point value.
#[derive(Serialize)]
struct JsonExpense<'a> {
    date: &'a str,
    amount: String,
    category: &'a str,
}

/// Formats the expenses as a JSON array sorted by date, indented by two spaces and followed by
/// a line break. Each expense is an object with the `date`, `amount` and `category` strings.
/// Expenses with the same date keep the order in which they were recorded; with no expenses
/// the array is empty: `[]`.
pub fn format_json(mut expenses: Vec<Expense>) -> String {
    expenses.sort_by(|a, b| a.date.cmp(&b.date));
    let rows: Vec<JsonExpense> = expenses
        .iter()
        .map(|e| JsonExpense {
            date: &e.date.0,
            amount: e.amount.to_string(),
            category: &e.category,
        })
        .collect();
    let mut json = serde_json::to_string_pretty(&rows)
        .expect("a list of objects with string fields always serializes");
    json.push('\n');
    json
}

fn is_digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit())
}

fn days_in_month(year: u32, month: u32) -> u32 {
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A temporary directory, unique for each test, removed when the test ends.
    struct TempDir(PathBuf);

    impl TempDir {
        fn new(name: &str) -> TempDir {
            let dir = std::env::temp_dir().join(format!(
                "dm-pilot-expenses-unit-{}-{name}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            TempDir(dir)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn env(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<OsString> {
        let pairs: Vec<(String, String)> = pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        move |name| {
            pairs
                .iter()
                .find(|(k, _)| k == name)
                .map(|(_, v)| OsString::from(v))
        }
    }

    /// Amounts with zero, one or two decimals and either separator become cents.
    #[test]
    fn amount_accepts_up_to_two_decimals_with_dot_or_comma() {
        for (text, shown) in [
            ("12", "12.00"),
            ("12.5", "12.50"),
            ("12.50", "12.50"),
            ("12,05", "12.05"),
            ("0.01", "0.01"),
            ("007.10", "7.10"),
        ] {
            assert_eq!(
                Amount::parse(text).unwrap().to_string(),
                shown,
                "input {text}"
            );
        }
    }

    /// Zero, negative, malformed, over-precise and too large amounts are refused.
    #[test]
    fn amount_rejects_invalid_text() {
        for text in [
            "",
            "abc",
            "0",
            "0.00",
            "-5",
            "+5",
            " 5",
            "12.",
            ".5",
            "1.234",
            "1.2.3",
            "1,000.50",
            "12.5x",
            "99999999999999999999",
            "184467440737095517",
            "184467440737095516.16",
        ] {
            assert!(Amount::parse(text).is_err(), "input {text:?} was accepted");
        }
    }

    /// Existing dates are accepted, February 29 included in leap years.
    #[test]
    fn date_accepts_existing_dates() {
        for text in ["2026-03-14", "2024-02-29", "2000-02-29", "2026-12-31"] {
            assert_eq!(Date::parse(text).unwrap().to_string(), text);
        }
    }

    /// Dates that do not exist or are not in the YYYY-MM-DD format are refused.
    #[test]
    fn date_rejects_invalid_text() {
        for text in [
            "",
            "2023-02-29",
            "1900-02-29",
            "2026-13-01",
            "2026-00-10",
            "2026-01-00",
            "2026-04-31",
            "26-01-01",
            "2026/01/01",
            "2026-1-01",
            "2026-01-01x",
            "20é-01-01",
        ] {
            assert!(Date::parse(text).is_err(), "input {text:?} was accepted");
        }
    }

    /// Months in the YYYY-MM format are accepted.
    #[test]
    fn month_accepts_existing_months() {
        for text in ["2026-03", "2026-12", "2024-01"] {
            assert_eq!(Month::parse(text).unwrap(), Month(text.to_string()));
        }
    }

    /// Months that do not exist or are not in the YYYY-MM format are refused.
    #[test]
    fn month_rejects_invalid_text() {
        for text in [
            "",
            "2026-13",
            "2026-00",
            "2026-3",
            "26-03",
            "2026/03",
            "202603",
            "2026-03x",
            "2026-03-14",
            "20é-03",
        ] {
            assert!(Month::parse(text).is_err(), "input {text:?} was accepted");
        }
    }

    /// The category is trimmed and must not be empty or contain control characters.
    #[test]
    fn expense_checks_the_category() {
        let expense = Expense::parse("3.20", "2026-03-14", "  coffee ").unwrap();
        assert_eq!(expense.to_string(), "2026-03-14  3.20  coffee");
        for category in ["", "   ", "food\tdrinks", "food\ndrinks"] {
            assert!(Expense::parse("3.20", "2026-03-14", category).is_err());
        }
    }

    /// An expense written as a data file line reads back unchanged.
    #[test]
    fn expense_line_round_trip() {
        let expense = Expense::parse("42,9", "2026-01-31", "eating out").unwrap();
        assert_eq!(expense.to_line(), "2026-01-31\t42.90\teating out");
        assert_eq!(Expense::from_line(&expense.to_line()).unwrap(), expense);
    }

    /// Data file lines without exactly three tab-separated fields are refused.
    #[test]
    fn expense_line_rejects_wrong_field_count() {
        for line in ["", "2026-01-31\t42.90", "2026-01-31\t42.90\tbooks\textra"] {
            assert!(
                Expense::from_line(line).is_err(),
                "line {line:?} was accepted"
            );
        }
    }

    /// The list is sorted by date, keeps the recording order within a date and aligns amounts.
    #[test]
    fn format_list_sorts_by_date_and_aligns_amounts() {
        let expenses = vec![
            Expense::parse("120", "2026-02-10", "rent share").unwrap(),
            Expense::parse("3.5", "2026-02-01", "coffee").unwrap(),
            Expense::parse("18.40", "2026-02-10", "groceries").unwrap(),
        ];
        assert_eq!(
            format_list(expenses),
            "2026-02-01    3.50  coffee\n\
             2026-02-10  120.00  rent share\n\
             2026-02-10   18.40  groceries\n"
        );
    }

    /// An empty list says that nothing is recorded.
    #[test]
    fn format_list_reports_no_expenses() {
        assert_eq!(format_list(Vec::new()), "No expenses recorded.\n");
    }

    /// The total sums all amounts, or those of the given month only; with none it is 0.00.
    #[test]
    fn format_total_sums_all_or_one_month() {
        let expenses = vec![
            Expense::parse("120", "2026-02-10", "rent share").unwrap(),
            Expense::parse("3.5", "2026-03-01", "coffee").unwrap(),
            Expense::parse("18.40", "2026-02-28", "groceries").unwrap(),
        ];
        let month = |text| Month::parse(text).unwrap();
        assert_eq!(format_total(&expenses, None), "141.90\n");
        assert_eq!(format_total(&expenses, Some(&month("2026-02"))), "138.40\n");
        assert_eq!(format_total(&expenses, Some(&month("2026-03"))), "3.50\n");
        assert_eq!(format_total(&expenses, Some(&month("2025-02"))), "0.00\n");
        assert_eq!(format_total(&[], None), "0.00\n");
    }

    /// The total of amounts that together exceed a u64 number of cents is still exact.
    #[test]
    fn format_total_does_not_overflow() {
        let largest = Expense::parse("184467440737095516.15", "2026-01-01", "test").unwrap();
        assert_eq!(
            format_total(&[largest.clone(), largest], None),
            "368934881474191032.30\n"
        );
    }

    /// The JSON export is sorted by date, keeps the recording order within a date and writes
    /// the amounts as strings with two decimals.
    #[test]
    fn format_json_sorts_by_date_and_keeps_amounts_as_strings() {
        let expenses = vec![
            Expense::parse("120", "2026-02-10", "rent share").unwrap(),
            Expense::parse("3.5", "2026-02-01", "coffee").unwrap(),
            Expense::parse("18,40", "2026-02-10", "groceries").unwrap(),
        ];
        assert_eq!(
            format_json(expenses),
            r#"[
  {
    "date": "2026-02-01",
    "amount": "3.50",
    "category": "coffee"
  },
  {
    "date": "2026-02-10",
    "amount": "120.00",
    "category": "rent share"
  },
  {
    "date": "2026-02-10",
    "amount": "18.40",
    "category": "groceries"
  }
]
"#
        );
    }

    /// With no expenses the JSON export is an empty array.
    #[test]
    fn format_json_of_no_expenses_is_an_empty_array() {
        assert_eq!(format_json(Vec::new()), "[]\n");
    }

    /// Quotes and backslashes in the category are escaped; other characters are kept as they are.
    #[test]
    fn format_json_escapes_the_category() {
        let expense = Expense::parse("2.40", "2026-02-01", r#"café "Da Rosa" \ bar"#).unwrap();
        assert!(
            format_json(vec![expense]).contains(r#""category": "café \"Da Rosa\" \\ bar""#),
            "quotes or backslash not escaped"
        );
    }

    /// The largest accepted amount is written exactly.
    #[test]
    fn format_json_keeps_the_largest_amount_exact() {
        let largest = Expense::parse("184467440737095516.15", "2026-01-01", "test").unwrap();
        assert!(format_json(vec![largest]).contains(r#""amount": "184467440737095516.15""#));
    }

    /// EXPENSES_FILE wins over the user data directory.
    #[test]
    fn data_file_prefers_expenses_file() {
        let var = env(&[
            ("EXPENSES_FILE", "/srv/example/costs.tsv"),
            ("XDG_DATA_HOME", "/home/example/.data"),
            ("HOME", "/home/example"),
        ]);
        assert_eq!(
            data_file(var).unwrap(),
            PathBuf::from("/srv/example/costs.tsv")
        );
    }

    /// Without EXPENSES_FILE the file is in XDG_DATA_HOME, or in HOME/.local/share.
    #[test]
    fn data_file_falls_back_to_the_user_data_directory() {
        let var = env(&[
            ("XDG_DATA_HOME", "/home/example/.data"),
            ("HOME", "/home/example"),
        ]);
        assert_eq!(
            data_file(var).unwrap(),
            PathBuf::from("/home/example/.data/dm-pilot-expenses/expenses.tsv")
        );
        let var = env(&[
            ("EXPENSES_FILE", ""),
            ("XDG_DATA_HOME", ""),
            ("HOME", "/home/example"),
        ]);
        assert_eq!(
            data_file(var).unwrap(),
            PathBuf::from("/home/example/.local/share/dm-pilot-expenses/expenses.tsv")
        );
    }

    /// Without any usable variable the data file cannot be chosen.
    #[test]
    fn data_file_fails_without_home() {
        assert!(data_file(env(&[])).is_err());
    }

    /// Appended expenses are read back in order, and a missing directory is created.
    #[test]
    fn append_and_load_round_trip() {
        let dir = TempDir::new("round-trip");
        let path = dir.0.join("nested").join("expenses.tsv");
        assert_eq!(load(&path).unwrap(), Vec::new());
        let first = Expense::parse("9.99", "2026-05-02", "books").unwrap();
        let second = Expense::parse("1.20", "2026-05-01", "bus ticket").unwrap();
        append(&path, &first).unwrap();
        append(&path, &second).unwrap();
        assert_eq!(load(&path).unwrap(), vec![first, second]);
    }

    /// A malformed data file line is reported with its line number.
    #[test]
    fn load_reports_the_malformed_line() {
        let dir = TempDir::new("malformed");
        let path = dir.0.join("expenses.tsv");
        fs::write(
            &path,
            "2026-05-01\t1.20\tbus ticket\n2026-05-02\tten\tbooks\n",
        )
        .unwrap();
        let error = load(&path).unwrap_err();
        assert!(error.contains("line 2"), "unexpected error: {error}");
    }
}
