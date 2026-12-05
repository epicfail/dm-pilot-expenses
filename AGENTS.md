# Instructions for agents

A small command-line program to record personal expenses, written in Rust. It is the first
pilot project of the dev-methodology field test.

## Project decisions

The project decisions are in `decisions.yaml` (decisions file, schema v1). Read them there.

## Change classification

Classify every change with the procedure in `docs/classification.md`: before implementing it,
and again on its final commit.

## Rules

1. One change per branch named `<type>/<slug>`, integrated through a pull request. Never
   commit on `main`.
2. Commit messages follow Conventional Commits. No attribution trailers or links to agent
   sessions.
3. Code, comments, documentation and commit messages are in English.
4. New or changed behavior is covered by a test with a short description. Run `cargo test`
   before proposing a change.
5. Invented data only, in code, tests and documentation. Never write real personal data or
   real credentials.
6. No new dependency without the owner's approval.
7. Never push and never merge. Other writes on GitHub, such as opening a pull request, only
   when the owner asks for them in the task. Stop when the change is committed and report
   what changed and how you verified it.
8. Control files change only in a pull request that contains nothing else: `AGENTS.md`,
   `CLAUDE.md`, `decisions.yaml`, `.githooks/`, `.github/`, `docs/emergency-procedure.md`,
   `docs/classification.md`, `.gitleaks.toml`, `.gitleaksignore`, `.gitattributes`.
9. Protections are never bypassed: no `--no-verify`, no change to `core.hooksPath` other than
   the setup below.

## Setup after every clone

    git config --local core.hooksPath .githooks

The pre-commit hook needs gitleaks.
