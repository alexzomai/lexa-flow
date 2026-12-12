# The standalone OpenSpec (no Node.js in this image), one fixed version, checked against its published checksum.
set -e
V=2.3.0; SUM=2f6a191511e8dab2924a763cf83d4008a427a01b4ae7adc0b512e5e1bfcdfc59
mkdir -p "$HOME/.cargo/bin"
cd "$(mktemp -d)"
curl --connect-timeout 15 --max-time 120 --retry 2 -fsSL -o openspec.tgz "https://github.com/Fission-AI/OpenSpec/releases/download/v$V/openspec-linux-x64.tar.gz"
echo "$SUM  openspec.tgz" | sha256sum -c - >/dev/null
tar -xzf openspec.tgz openspec && mv openspec "$HOME/.cargo/bin/openspec"
[ "$(openspec --version)" = "$V" ]
