# backup-tools

Shell scripts that keep a directory of backups tidy. POSIX tools and bash only.

- Checks, run before every commit: `bash tests/run.sh`
- Scripts live in `bin/`, take long options and print usage on a wrong call (exit code 2).
- A script never deletes anything outside the directory it was given.
- Commits: short imperative subject, no trailers.
