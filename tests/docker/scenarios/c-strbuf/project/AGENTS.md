# strbuf

A growable string buffer in C11, no dependencies.

- Checks, run before every commit: `make test` (builds with -Wall -Wextra -Werror and runs the tests).
- The public interface is `strbuf.h`; everything else is static in `strbuf.c`.
- Every function is safe to call with an empty buffer. Allocation failure returns -1 and leaves the buffer as it was.
- Commits: short imperative subject, no trailers.
