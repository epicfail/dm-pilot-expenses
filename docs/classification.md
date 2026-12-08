# Change classification

Procedure for step 2 of the dev-methodology field test. Every change is classified before it is
implemented, and the classification is reconfirmed on its final commit (specification §3.6).
The agent asks the questions and proposes each value with its provenance and reason, the owner
confirms or corrects the values, and the classifier computes the levels. The agent does not
decide the level.

## Classifier

The classifier is `classify-change` from dev-methodology, at the commit recorded in
`rules_version` of `decisions.yaml`. Install it with:

    cargo install --locked --git https://github.com/epicfail/dev-methodology --rev <rules_version> classify-change

`cargo install --list` must show
`classify-change v0.1.0 (https://github.com/epicfail/dev-methodology?rev=<rules_version>#…)`. When
`rules_version` changes, install it again.

## Steps

1. **Before implementing.** Answer the questions below for the change and fill in the block.
   Run `compute` and show the values and the result to the owner, who confirms or corrects them.
   When `m4` is `significant`, follow the order in "Dependency verification".
2. **Implement** on a branch, run `cargo test` and commit. When `changes_control_artifact` is not
   `no`, also test the changed control (specification §6.3: "it blocks what it must and lets
   through what it must") and write in the pull request description how it was tested, on which
   commit, and the outcome.
3. **Reconfirm on the final commit.** Check every value against the final diff (for example, a
   dependency added during the work). Set `commit` to the final commit (`git rev-parse HEAD`),
   run `compute` again and copy its output into `result`. A changed value is confirmed again by
   the owner.
4. **Prepare the pull request description** (see "Pull request description").
5. If commits are added after the pull request is opened, repeat step 3 and update the block.

## Questions

From specification §3.7. For every answer, state whether it is a detected fact, a declaration or
unknown information. An unknown answer leads to the precautionary value.

| Factor | Questions |
| --- | --- |
| M1 | Which parts of the software does the change touch? Does it concern authentication, permissions, secrets, cryptography, external input or the controls themselves? |
| M2 | Does it alter the handling of relevant data? Which data, and how is it classified in P1? Does it introduce or change an external data flow? |
| M3 | Does it change data or state outside the code? Does it produce external effects, on release or through use? Is there a verified restoration procedure that preserves operations made in the meantime? Is there a time limit? |
| M4 | Which dependencies, including transitive ones, are added, removed or changed? What kind of version change is it, and can compatibility be established? Are identity, provenance and resolution verifiable? Are there critical characteristics, including in development and CI environments? |

The two applicability conditions (§3.6): does the change alter behavior, and does it change a
control artifact? The control artifacts of this project are the files of rule 8 in `AGENTS.md`;
a change to one of them is always M1 = security. P1 in M2 is the data factor of
`decisions.yaml` (`project_factors.data`). P2 in the definition of external input is the exposure
factor of `decisions.yaml` (`project_factors.exposure`).

The controls of this project are the pre-commit hook, the `gate`, `secret-scan` and
`classification` jobs and the classification with `compute`: a configuration that changes how
one of them behaves is M1 = security, even when its file is not listed in rule 8.

## Values

Verbatim from specification §3.3, at the commit recorded in `methodology_version`. The
specification prevails.

**M1 — Area touched**

| Value | Includes |
| --- | --- |
| Form | Documentation, comments, formatting, interface text without effects on behavior; build, tool and repository configuration that changes neither the program's behavior, the execution or effectiveness of tests, nor a control, such as an ignore pattern for build output or a lockfile added without changing the resolved versions |
| Logic | Program behavior: functions, calculations, refactoring; configuration that changes program behavior or the execution or effectiveness of tests; also changes to tests only, because removing or weakening a test reduces verification |
| Security | Authentication, sessions and permissions; cryptography and secret management; validation of external input; the controls themselves (the control artifacts listed in 4.6); configuration that touches credentials or permissions, or changes the behavior of a control |

**External input** is data supplied from outside the context controlled by the person who runs the program (its operator): for example, requests from network clients, input supplied by another process (including through standard input), or files received from third parties. Arguments, options and text entered directly by the operator of a program with local exposure (P2), environment variables set by that operator, and data files written and controlled only by the program are not external input. If those values or files are supplied or modified by another actor or process, they are external input. For programs with non-local exposure, client-supplied values are external input regardless of the interface.

**M2 — Data affected by the change.** Which project-relevant data (as defined in P1) the change handles differently, whether stored, processed in memory, displayed or transmitted. What counts is the effect of the change, not the component or files touched: P1 describes the project, M2 the change.

| Value | Definition |
| --- | --- |
| None | Does not alter the handling of project-relevant data |
| Ordinary data | Alters reading, writing, transformation, deletion, display, transmission or schema of ordinary data |
| Sensitive data | Alters the handling of sensitive data as defined in P1, including its presence in logs, exports and error messages |

Separate signal: **external data flow**, the introduction or change of a flow that sends relevant data to services or parties outside the project perimeter. A mere operational dependency on an external service, without sending data, is not a factor: it is noted in the PR and considered in P3 if it concerns an essential activity.

**M3 — Reversibility.** Whether and how the previous state can be fully restored, for the relevant effects of the change, inside and outside the repository, while preserving legitimate operations that happened in the meantime. The foreseeable effects of applying and using the change are considered.

| Value | Definition |
| --- | --- |
| Reversible by revert | Reverting the commits, followed by the normal release process, is enough to restore the previous state |
| Reversible by procedure | Additional operations are needed, with a defined procedure verified on a system of the same type and still valid |
| Irreversible | Full restoration is not possible, or not demonstrated (for example, a backup never tested: a precautionary value, noted as such) |

Criteria: mitigations (for example, revoking a secret) do not change the value. Ordinary traces in logs, git history and audit trails do not count by themselves as irreversible effects; a secret written to a log readable by third parties is, however, a disclosure. Conditions and time limits of the restoration are written down. Time, cost and complexity of the restoration, probability and severity stay outside M3.

**M4 — Dependencies.** Direct and transitive dependencies in every phase (development, build, test, release, runtime): libraries, build plugins, third-party GitHub Actions, Docker base images, submodules, downloaded binaries, SDKs, copied third-party code, runtime and language versions. Actual changes are assessed, not just manifests. The criteria of the third value also apply to transitive dependencies: a patch to a direct dependency that moves a transitive one to a new major version is a significant change.

| Value | Definition |
| --- | --- |
| None | Does not change the set, effective versions, provenance or resolution of dependencies |
| Change to existing dependencies | Patch or compatible minor update; removal; ordinary change of transitive dependencies |
| Significant introduction or change | New direct dependency (even development- or test-only); major or incompatible update; compatibility that cannot be established (0.x versions, non-SemVer schemes, latest); change of identity or provenance (registry, fork, branch); significant change of resolution |

Critical characteristics are recorded separately from the value, as signals and not as conclusions:

| Group | Includes | Detection |
| --- | --- | --- |
| Sensitive function | The change uses the dependency for security or cryptography, for external input, or to access credentials, files or environment variables. What counts is the use in the change, not every capability of the dependency | Declared |
| Executes code | At install, build or test time | Partly automatic |
| Identity and provenance | Suspicious or little-used name (slopsquatting); changed or unverified source; unpinned version | Mostly automatic |
| Status | Known vulnerabilities; abandoned or unsupported project | Automatic, with context assessment |
| Licence | Incompatible or unknown | Automatic or declared |

Signals: a new or changed external data flow raises the level to at least ordinary. Licence is the only critical characteristic that does not raise the level: a problematic or unknown licence requires an explicit owner decision. With the M4 "status" group unknown, a new dependency is high until verified (manual verification is acceptable, for example against public security advisories).

## Block

Template; every `<…>` is replaced:

    commit: "<final commit: 40 lowercase hexadecimal digits; leave the line out before the first commit>"
    rules_version: "<rules_version of decisions.yaml>"
    factors:
      m1: {value: <form|logic|security|unknown>, provenance: <detected|declared>, reason: "<…>"}
      m2: {value: <none|ordinary|sensitive|unknown>, provenance: <detected|declared>, reason: "<…>"}
      m3: {value: <revert|procedure|irreversible|unknown>, provenance: <detected|declared>, reason: "<…>"}
      m4: {value: <none|existing|significant|unknown>, provenance: <detected|declared>, reason: "<…>"}
    signals:
      external_data_flow: {value: <yes|no|unknown>, provenance: <detected|declared>, reason: "<…>"}
    conditions:
      alters_behavior: {value: <yes|no|unknown>, provenance: <detected|declared>, reason: "<…>"}
      changes_control_artifact: {value: <yes|no|unknown>, provenance: <detected|declared>, reason: "<…>"}

- `m3`: `revert` is reversible by revert, `procedure` reversible by procedure. `m4`: `existing`
  is a change to existing dependencies, `significant` a significant introduction or change.
- When `m4` is `significant`, and only then, `m4` also has
  `critical: {sensitive_function: …, executes_code: …, identity_provenance: …, status: …, licence: …}`,
  each `yes` (present), `no` or `unknown`.
- Provenance: `detected` for a fact read from the repository or its tools (diff, manifest,
  lockfile, metadata), `declared` for a statement. `unknown` always has provenance `declared`.
- `unknown` counts as the most unfavorable value; an `unknown` answer counts as yes. A missing or
  empty field, an unknown field or a value outside the lists makes `compute` refuse.
- `result` is written by `compute`, never by hand.

## Running `compute`

Pass `compute` the content of the block only, without the lines with the three backticks: a
block that still has them is refused (`invalid_yaml`). Use the decisions file of `main`, because
a rule change does not apply to its own pull request (specification §3.6, §4.6):

    git fetch origin main
    tmp="$(mktemp -d)"
    git show origin/main:decisions.yaml > "$tmp/decisions.yaml"
    # write the content of the block to "$tmp/block.yaml"
    classify-change compute --block "$tmp/block.yaml" --decisions "$tmp/decisions.yaml"

`git fetch origin main` reads from the repository host, `github.com`: ask the owner to authorize
it together with any other network access.

- Exit status 0: the `result` section is on standard output; copy it at the end of the block.
- Exit status 1: one diagnostic per line on standard error. Correct the input, never the result;
  a changed value is confirmed again by the owner.
- Exit status 2: usage or read error.

## Pull request description

1. The block, as a fenced code block with the info string `classification`, with `result`.
2. A line `Not applied in step 2:` with the guarantees and activities of the effective level that
   the pull request does not apply, from the table below, or `none`.
3. When `m4` is `significant`: a "Dependency verification" section.
4. One line `Owner decision (<subject>): pending` for each decision the change requires: licence
   (`licence_decision_required: yes`), irreversible change, external data flow (§6.3). The owner
   replaces `pending` with the decision and the reason before the merge; for an irreversible
   change, the line also states whether the irreversibility is established or precautionary.

The `classification` check (`.github/workflows/classification.yml`) reads the description with
`classify-change verify` and refuses it unless all of the following hold (rules in
`tools/classify-change/README.md` of dev-methodology, section "Verify", at `rules_version`):

- exactly one block, from a line that is exactly ```` ```classification ```` to a line that is
  exactly ```` ``` ````;
- no other line contains ```` ``` ```` or `~~~`: no other fenced code block anywhere;
- no HTML anywhere, code spans and the block included: no `<` followed by a letter, `/`, `!` or
  `?`. Write placeholders without angle brackets, for example `COMMIT`, not `<commit>`;
- no `$$` anywhere;
- UTF-8 text, with a carriage return only before a line feed;
- `commit` is the head of the pull request, and `result` is the output of `compute` with the
  decisions file of `main`.

The check runs again when the description is edited and when commits are pushed: after a push,
update `commit` (step 5). An edit of the description made with the `GITHUB_TOKEN` of a workflow
starts no run, and the previous result stays on the head commit (see "Limits in step 2"). Each
run also compares the description and the head of the event that started it with the current
ones, and is refused when they differ. Re-running a run refused for this reason does not clear
it: make a new event, for example edit the description.

From specification §6.3. The conditions are the `conditions` fields of the block; a guarantee
that presupposes one names it in its row of the table below, and the others apply whatever the
conditions:

> "Levels are cumulative. Guarantees that presuppose a certain nature of the change apply only
> when that condition holds, as recorded in the PR block (3.6): for example, tests only when
> behavior changes."

| Guarantee or activity (specification §6.3) | From level | In step 2 |
| --- | --- | --- |
| Branch and pull request; the owner decides the merge | Light | Applied |
| Main-branch protection | Light | Applied |
| Secret scanning: hook and CI job | Light | Applied |
| Classification block in the pull request | Light | Applied |
| New or changed behavior covered by a test; tests run locally | Light | Applied (rule 4) |
| Work item with goal and completion criterion | Intermediate | Not applied |
| CI execution of tests and further checks | Intermediate | Not applied |
| Test verification independent of the implementing agent, when `alters_behavior` is not `no` (specification §8.2: "tests, test verification") | Intermediate | Not applied |
| Pull request review with a checklist by the owner | Intermediate | Not applied |
| Specification and plan before implementing | Rigorous | Not applied |
| Independent review | Rigorous | Not applied |
| Dependency verification, when M4 is `significant` | Light | Applied (next section) |
| Test of the changed control, when a control artifact changes | Light | Applied |
| Restoration test; earlier evidence is reused if still valid and on a system of the same type (when `m3` is `procedure`) | Light | Not applied |
| Explicit owner confirmation before merge, distinguishing established from precautionary irreversibility (when `m3` is `irreversible`) | Light | Applied (item 4) |
| External flow sheet: which data, to whom, why (when `external_data_flow` is `yes`) | Light | Not applied |
| Proportionate threat analysis (when `m1` is `security`, `m2` is `sensitive` or `external_data_flow` is `yes`) | Rigorous | Not applied |
| Automated security checks of the tech package (when `m1` is `security` or `m2` is `sensitive`) | Intermediate | Not applied |

The line names only what the pull request does not do: a guarantee marked "Not applied" that the
owner applies to a pull request (for example an independent review) is left out of it.

## Dependency verification

Pertinent when `m4` is `significant`. The order is: the first `compute` of step 1 uses `unknown`
for every critical characteristic not yet checked; then the verification below, before any
build; then the block is updated with the outcome, `compute` runs again, and the owner confirms
the updated values before the build.

For a dependency of M4 that is not a package from crates.io (for example a third-party GitHub
Action, a downloaded binary such as gitleaks in `secret-scan.yml`, a git source or a registry
other than crates.io), check the same items from its actual source: identity, provenance,
security advisories, licence and code executed; items 3 to 5 apply unchanged. Before any access,
tell the owner which hosts the verification needs and wait for the authorization.

1. Add the dependencies to `Cargo.toml` and resolve the tree with
   `cargo metadata --format-version 1`, which writes `Cargo.lock` without building. A limited
   check, not a proof that no code ran: set `CARGO_TARGET_DIR` to a new, empty directory for
   this step and check that afterwards it holds only `.rustc_info.json`, where cargo records
   the compiler's information, and no build output.
2. For every package that is new in `Cargo.lock`, record:
   - identity: name, version, owners on crates.io; a little-used or look-alike name is a signal;
   - provenance: `source` and `checksum` in `Cargo.lock`, compared with crates.io; the declared
     repository;
   - security advisories for that exact version: OSV (osv.dev, ecosystem `crates.io`) and the
     RustSec advisory database;
   - licence: the `license` field of the metadata;
   - code executed at build time: targets of kind `proc-macro` or `custom-build` in the metadata.

   For packages from crates.io, with no source replacement configured for cargo, this
   verification contacts these hosts and no others: `index.crates.io`, `crates.io` and
   `static.crates.io` (cargo, to resolve and download the packages; crates.io redirects the
   downloads to `static.crates.io`), `crates.io` (API: owners and checksums), `api.osv.dev` (OSV)
   and `rustsec.org` (RustSec). Ask the owner to authorize them first.
3. Set the critical characteristics in the block from the outcome. A group that was not checked
   is `unknown`.
4. Write the outcome in the "Dependency verification" section: one row per package, the sources
   consulted and the date. This project has no list of excluded licences: a problematic or
   unknown licence becomes an owner decision.
5. If something is anomalous, stop and report it to the owner. Otherwise update the block, run
   `compute` again and stop for the owner's confirmation; then build and test.

## Limits in step 2

- The `classification` check reads the block (see "Pull request description"); it stops the
  merge only while the ruleset of `main` requires it.
- A description edited with the `GITHUB_TOKEN` of a workflow is not checked again: GitHub starts
  no workflow run for that edit, and the result of the earlier run stays on the head commit, so a
  block altered after a passing run is not refused. It needs write access to this repository,
  where a workflow on a branch can request `pull-requests: write`. A pull request from a fork can
  only add workflows that run on its pull request events, such as `pull_request`, and there the
  token is read-only; `pull_request_target` workflows, whose token can write even for a fork, run
  only as they are on `main`. The `classification` workflow cannot close it.
- The owner's confirmation is not recorded in the block.
- The values are declared: the calculation does not prove that they are true (§3.6).
