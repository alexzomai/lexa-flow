echo "NOTES_TITLE=Sandbox notes" > .env.local
# Something else on this machine already listens on the dev server's port.
mkdir -p /home/agent/other-service && cd /home/agent/other-service && echo "another service" > index.html
setsid nohup python3 -m http.server 27600 --bind 127.0.0.1 >/dev/null 2>&1 &
