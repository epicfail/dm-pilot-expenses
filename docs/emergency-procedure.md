# Emergency procedure: broken required check

Applies when the required check `gate` fails or does not complete on a correct pull request,
so that nothing can be merged.

The protection rules of `main` (the ruleset and its required check) are never changed or
disabled to get out of an emergency, by anyone, the owner included. There are two ways out.

1. **Fix through a pull request.** When the cause is in this repository (for example the
   workflow, the decisions file or the recorded validator commit), fix it in a pull request
   that contains only the fix. The check of that pull request runs the corrected workflow, so
   it can pass and the pull request is merged as usual.
2. **Wait.** When the cause is external (for example GitHub Actions, the Rust toolchain of the
   runner, crates.io or the methodology repository unavailable), wait until it is resolved,
   then run the check again.

The fix pull request can stay blocked too. In that case the pilot stops: nothing is merged
until the check passes, and the problem is written in the record of the field test.
