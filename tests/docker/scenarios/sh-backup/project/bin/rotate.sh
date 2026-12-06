#!/bin/bash
# Keeps the newest N backups (files named backup-*.tar) in a directory and deletes the older ones.
# usage: rotate.sh --dir <directory> --keep <N>
set -euo pipefail
dir= keep=
while [ $# -gt 0 ]; do
  case $1 in
    --dir) dir=${2:-}; shift 2 ;;
    --keep) keep=${2:-}; shift 2 ;;
    *) echo "usage: rotate.sh --dir <directory> --keep <N>" >&2; exit 2 ;;
  esac
done
if [ -z "$dir" ] || [ -z "$keep" ]; then echo "usage: rotate.sh --dir <directory> --keep <N>" >&2; exit 2; fi
cd "$dir"
ls -1t backup-*.tar 2>/dev/null | tail -n +"$keep" | while read -r old; do
  rm -f -- "$old"
  echo "removed $old"
done
