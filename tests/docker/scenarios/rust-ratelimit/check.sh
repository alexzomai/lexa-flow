cargo test -q 2>&1 | grep -E "test result|error" | tail -4
