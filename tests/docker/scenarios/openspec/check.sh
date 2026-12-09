python3 -m unittest discover -s tests 2>&1 | tail -3
openspec validate --all --strict 2>&1 | tail -1
openspec list 2>&1 | head -5
