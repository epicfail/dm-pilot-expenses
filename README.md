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

Print the sum of the recorded amounts, of all expenses or of one month (`YYYY-MM`) only:

    $ dm-pilot-expenses total
    132.50
    $ dm-pilot-expenses total 2026-02
    0.00

The sum is `0.00` when nothing is recorded, or nothing in that month.

Print the recorded expenses as JSON, sorted by date, for use in other programs:

    $ dm-pilot-expenses export --json
    [
      {
        "date": "2026-03-01",
        "amount": "120.00",
        "category": "rent share"
      },
      {
        "date": "2026-03-14",
        "amount": "12.50",
        "category": "groceries"
      }
    ]

The amount is a string with two decimals, so that it stays exact. The output is `[]` when
nothing is recorded.

The amount is positive, with at most two decimals; both `.` and `,` work as decimal
separator. Put a category that contains spaces in quotes, such as `"rent share"`.

## Exit status

- `0`: the command succeeded. `help`, `--help` and `-h` also exit with `0`, after printing
  the usage on standard output.
- `1`: the command failed, for example because of an invalid amount, date, category or
  month, a malformed line in the data file, a data file that cannot be read or written, or no
  way to locate the data file. A message that starts with `error:` on standard error gives the
  cause.
- `2`: wrong usage, such as an unknown command, a wrong number of arguments or `export`
  without `--json`. The usage is printed on standard error.

For example:

    $ dm-pilot-expenses add 0 2026-03-14 groceries
    error: invalid amount '0': expected a positive number with at most two decimals, such as 12.50
    $ echo $?
    1

## Data file

The expenses are kept in a plain text file, one per line, with date, amount and category
separated by tabs. The file is `$XDG_DATA_HOME/dm-pilot-expenses/expenses.tsv`, or
`~/.local/share/dm-pilot-expenses/expenses.tsv` when `XDG_DATA_HOME` is not set. Set
`EXPENSES_FILE` to use another file.

## Development

    cargo test
