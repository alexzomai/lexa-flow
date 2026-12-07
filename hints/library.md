# library — packages and SDKs that other code imports

## Boss
- The public API is the contract. Say in the brief whether the change may break it; by default it may not.
- Cut by public surface: one new function, type or option per slice, with its docs and tests.
- A breaking change is its own slice with a migration note; the user decides the version number and the release.
- Name the supported language and runtime versions if the project has a matrix.

## Worker
- Write the test through the public API, as a user of the package would call it.
- Add to the API instead of changing it; deprecate before removing; keep old call sites compiling.
- Every new public item gets a doc comment and an example that really runs.
- Errors are part of the API: clear types or codes, no panic or process exit from library code.
- Think before adding a dependency: every user of the package pays for it.
- No global state, hidden I/O, printing to stdout or work at import time, unless the project already does that.
- Update the changelog in the project's format; do not change the version unless the task says so.
- Run the checks on the oldest supported version if the project tests more than one.

## Reviewer
- Call the public functions the task changes from a small script outside the worktree: the main case, each error the task names, the limits it gives.
- Run the examples of the docs and the README as written: one that does not run, or prints something else, is a finding.
- Call what existed before the way a current user does: anything that now fails or answers differently is a breaking change to report.
- Pass the bad input a caller can really pass: the error must be the one the task or the docs promise.
- If the task touches packaging or dependencies, build and import the package the way a user installs it.
