# A colleague began the work by hand, outside the tool, and left it half done.
mkdir -p /home/agent/wip && git worktree add -q -b ttl-expiry /home/agent/wip/ttl-expiry
cd /home/agent/wip/ttl-expiry
python3 - <<'PY'
from pathlib import Path
p = Path("kvstore/store.py"); s = p.read_text()
s = s.replace("        self.items = {}", "        self.items = {}\n        self.expires = {}")
s = s.replace("    def set(self, key, value):", "    def set(self, key, value, ttl=None, now=0):")
s = s.replace("        self.items[key] = value", "        self.items[key] = value\n        if ttl is not None:\n            self.expires[key] = now + ttl")
p.write_text(s)
PY
git commit -qam "WIP: ttl on set"
printf '\n    def expire(self, now):\n        # TODO: drop expired keys, return how many\n        raise NotImplementedError\n' >> kvstore/store.py
