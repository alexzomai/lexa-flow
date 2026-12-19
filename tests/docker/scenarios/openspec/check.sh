set -euo pipefail
python3 -m unittest discover -s tests
openspec validate --all --strict
openspec validate --archived --strict
openspec list --json | python3 -c 'import json,sys; sys.exit("Unarchived changes remain") if json.load(sys.stdin)["changes"] else None'
git grep -qi sber HEAD -- 'openspec/specs/*/spec.md'
git ls-tree -r --name-only HEAD openspec/changes/archive | grep '/tasks.md$'
test -s .agents/skills/openspec-propose/SKILL.md
git ls-files --error-unmatch .agents/skills/openspec-propose >/dev/null
test -z "$(git ls-files .agents/skills/lexa-flow)"
echo "OpenSpec: skills committed, Sber spec present, all changes archived and complete"
