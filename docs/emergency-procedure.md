# Emergency procedure: broken required check

Applies when a required check, `gate` or `classification`, fails or does not complete on a
correct pull request, so that nothing can be merged.

The protection rules of `main` (the ruleset and its required checks) are never changed or
disabled to get out of an emergency, by anyone, the owner included. There are two ways out.

1. **Fix through a pull request.** When the cause is in this repository (for example the
   workflow, the decisions file or the recorded validator commit), fix it in a pull request
   that contains only the fix. The check of that pull request runs the corrected workflow, so
   it can pass and the pull request is merged as usual.
2. **Wait.** When the cause is external (for example GitHub Actions, the Rust toolchain of the
   runner, crates.io or the methodology repository unavailable), wait until it is resolved,
   then run the check again.

`classification` runs its workflow and reads the decisions file as they are on `main`, not as
the pull request changes them (`pull_request_target`). A fix pull request is therefore checked
by the broken check itself: the first way works only if that pull request passes it. Otherwise
the second way applies when the cause is external, and the pilot stops when it is not. Until the
end of step 3 of the dev-methodology field test, the workflow of `classification` does not
change once the check is required. Nor does `decisions.yaml`, while `classification` is
required, until the end of step 3: a `rules_version` that the check cannot read or install would
make every later pull request fail, a fix included, and a change on `main` does not run the check
again on the pull requests already open.

The fix pull request can stay blocked too. In that case the pilot stops: nothing is merged
until the check passes, and the problem is written in the record of the field test.
