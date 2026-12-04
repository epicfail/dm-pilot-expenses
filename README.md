# dm-pilot-expenses

A small command-line program to record personal expenses.

## Usage

From the repository, run the program with `cargo run -- <arguments>`, for example
`cargo run -- list`.

Record an expense with its amount, date (`YYYY-MM-DD`) and category:

    $ dm-pilot-expenses add 12.50 2026-03-14 groceries
    Recorded: 2026-03-14  12.50  groceries

List the recorded expenses, sorted by date:

    $ dm-pilot-expenses list
    2026-03-01  120.00  rent share
    2026-03-14   12.50  groceries

The amount is positive, with at most two decimals; both `.` and `,` work as decimal
separator. Put a category that contains spaces in quotes, such as `"rent share"`.

## Data file

The expenses are kept in a plain text file, one per line, with date, amount and category
separated by tabs. The file is `$XDG_DATA_HOME/dm-pilot-expenses/expenses.tsv`, or
`~/.local/share/dm-pilot-expenses/expenses.tsv` when `XDG_DATA_HOME` is not set. Set
`EXPENSES_FILE` to use another file.

## Development

    cargo test
