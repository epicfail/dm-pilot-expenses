use std::process::ExitCode;

use dm_pilot_expenses::{
    Expense, Month, append, data_file, format_json, format_list, format_total, load,
};

const USAGE: &str = "\
Usage:
  dm-pilot-expenses add <amount> <date> <category>
      Record an expense, for example: add 12.50 2026-03-14 groceries
  dm-pilot-expenses list
      List the recorded expenses sorted by date
  dm-pilot-expenses total [YYYY-MM]
      Print the sum of the recorded amounts, of all expenses or of one month only
  dm-pilot-expenses export --json
      Print the recorded expenses as JSON, sorted by date

The amount is positive, with at most two decimals. The date is in the YYYY-MM-DD format.
The expenses are kept in the file named by EXPENSES_FILE, or by default in
$XDG_DATA_HOME/dm-pilot-expenses/expenses.tsv (~/.local/share/dm-pilot-expenses/expenses.tsv).
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match args.as_slice() {
        ["add", amount, date, category] => add(amount, date, category),
        ["list"] => list(),
        ["total"] => total(None),
        ["total", month] => total(Some(*month)),
        ["export", "--json"] => export_json(),
        ["help" | "--help" | "-h"] => {
            print!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        _ => {
            eprint!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

fn add(amount: &str, date: &str, category: &str) -> Result<(), String> {
    let expense = Expense::parse(amount, date, category)?;
    append(&data_file(|name| std::env::var_os(name))?, &expense)?;
    println!("Recorded: {expense}");
    Ok(())
}

fn list() -> Result<(), String> {
    let expenses = load(&data_file(|name| std::env::var_os(name))?)?;
    print!("{}", format_list(expenses));
    Ok(())
}

fn total(month: Option<&str>) -> Result<(), String> {
    let month = month.map(Month::parse).transpose()?;
    let expenses = load(&data_file(|name| std::env::var_os(name))?)?;
    print!("{}", format_total(&expenses, month.as_ref()));
    Ok(())
}

fn export_json() -> Result<(), String> {
    let expenses = load(&data_file(|name| std::env::var_os(name))?)?;
    print!("{}", format_json(expenses));
    Ok(())
}
