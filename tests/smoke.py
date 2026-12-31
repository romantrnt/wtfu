"""Linux entry-point checks. The only configured PCM is ALSA's null sink."""
import atexit
import datetime as dt
import json
import os
from pathlib import Path
import pty
import select
import subprocess as sp
import sys
import tempfile
import termios
import time
import uuid

binary = str(Path(sys.argv[1]).resolve())
tmp = tempfile.TemporaryDirectory()
root = Path(tmp.name)
config = root / "null.conf"
config.write_text("pcm.!default { type null }\n")
env = dict(os.environ, XDG_STATE_HOME=str(root), ALSA_CONFIG_PATH=str(config),
           NO_COLOR="1", TZ="UTC", TERM="xterm-256color")
state = root / "wtfu" / "alarm.json"


def cli(*args, data="", ok=True):
    p = sp.run([binary, *args], input=data, capture_output=True, text=True,
               env=env, timeout=5)
    assert (p.returncode == 0) == ok, (args, p.stderr)
    return p.stdout


def until(predicate):
    for _ in range(100):
        if predicate():
            return
        time.sleep(.04)
    raise AssertionError("timed out")


def rpc():
    calls = [
        ("initialize", {"protocolVersion": "2025-06-18"}),
        ("tools/list", {}),
        ("tools/call", {"name": "stop_alarm", "arguments": {}}),
    ]
    lines = [json.dumps(dict(jsonrpc="2.0", id=i, method=m, params=p))
             for i, (m, p) in enumerate(calls)]
    replies = [json.loads(line)["result"] for line in
               cli("mcp", data="\n".join(lines)+"\n").splitlines()]
    assert replies[1]["tools"][0]["name"] == "stop_alarm"
    return replies[2]["isError"]


def start(*args):
    child=sp.Popen([binary, *args], env=env)
    atexit.register(lambda: child.terminate() if child.poll() is None else None)
    return child


assert cli("status").strip() == "idle"
cli("--headless", "25:00", ok=False)
future = (dt.datetime.now(dt.UTC)+dt.timedelta(hours=3)).strftime("%H:%M")
cli("--headless", *([future]*21), ok=False)
p = start("--headless", "--agent", *([future]*20))
until(lambda: state.exists() and len(json.loads(state.read_text())) == 20)
assert cli("status").count("armed") == 20
cli("--headless", future, ok=False)
assert rpc()  # cannot preemptively cancel
cli("stop", "2")
until(lambda: len(json.loads(state.read_text())) == 19)
p.terminate()
p.wait(timeout=3)
assert "interrupted" in cli("status")
p = start("--headless", "resume")
until(lambda: "armed" in cli("status"))
cli("stop")
assert p.wait(timeout=3) == 0

master, slave = pty.openpty()
termios.tcsetwinsize(slave, (24, 80))
p = sp.Popen([binary], stdin=slave, stdout=slave, env=env)
assert select.select([master], [], [], 3)[0]
time.sleep(.12)
os.read(master, 8192)
digits = future.replace(":", "").encode()
os.write(master, digits + b"+" + digits + b"a\r")
until(lambda: len(json.loads(state.read_text())) == 2)
assert "█".encode() in os.read(master, 16384)
termios.tcsetwinsize(slave, (6, 25))
time.sleep(.5)
os.write(master, b"\t\r")
until(lambda: len(json.loads(state.read_text())) == 1)
os.write(master, b"q")
assert p.wait(timeout=3) == 0
os.close(master)
os.close(slave)

now = dt.datetime.now(dt.UTC)
def alarm(seconds, agent):
    return dict(due=(now+dt.timedelta(seconds=seconds)).isoformat(),
                agent=agent, ten=False, id=str(uuid.uuid4()))

state.write_text(json.dumps([alarm(-601, True), alarm(-1, True),
                             alarm(-1, True), alarm(-1, False), alarm(600, True)]))
p = start("--headless", "resume")
until(lambda: cli("status").count("ringing") == 3)
time.sleep(.25)
assert not rpc()
until(lambda: cli("status").count("ringing") == 1)
assert rpc()
assert cli("status").count("armed") == 1
cli("stop")
assert p.wait(timeout=3) == 0
assert cli("status").strip() == "idle"
print("PASS: setup, resize, 20 timers, recovery, overlap, expiry, MCP and stop")

