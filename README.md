[**English**](README.md) | [Русский](README.ru.md) | [简体中文](README.zh-CN.md)

<img src="assets/wtfu.png" width="246" align="right" alt="WTFU 07:00">

# WTFU — Wake The Fuck Up

[Linux x86_64](https://github.com/romantrnt/wtfu/releases/latest) · [CI](https://github.com/romantrnt/wtfu/actions/workflows/ci.yml) · [MIT](LICENSE)

A terminal alarm for Linux. Four digits until the deadline. Three languages and a barking dog when you miss it.

<br clear="right">

![Last hour in the terminal](docs/hour.png)

**One hour left.** The digits turn red at `01:00`. At zero they pulse over the local date and time. Bells, synthetic barks and a buzzing siren cut across English, Mandarin and Russian voices. Only a 10 AM alarm gets the ten o’clock lines.

## Run it

[Download the Linux x86_64 release](https://github.com/romantrnt/wtfu/releases/latest). Extract the archive and run `./wtfu demo`. The binary needs glibc and libasound. The entire sound pack is embedded.

### From source

Use stable Rust 1.89+ and ALSA development headers. On Debian or Ubuntu install `build-essential pkg-config libasound2-dev` first.

```sh
git clone https://github.com/romantrnt/wtfu.git
cd wtfu
cargo install --locked --path .
wtfu demo                 # silent, 12 seconds
wtfu demo grid            # four tiles, also silent
wtfu                      # keyboard setup
```

Type four digits or use the arrows. **+** queues another time, **Del** removes the last queued time, **a** toggles agent access for this batch. **Enter** arms everything. For an audible three-second check, turn the volume down first and run `wtfu test`.

```sh
wtfu 07:30 08:15 10:00    # one window, up to 20 local times
wtfu 10:00 --headless     # foreground, no terminal UI
```

![Four concurrent countdowns](docs/grid.png)

Each tile counts down in hours and minutes, rounded up. Resize the terminal to reflow the grid. Small tiles use plain digits. Simultaneous alarms share one audio stream. **Tab** selects a tile, **Enter** dismisses the selection or the first ringing alarm (otherwise the earliest). **Esc**, **q** or **Ctrl-C** in the UI cancel all. No snooze.

From another terminal, run `wtfu status` for current numbers, `wtfu stop 2` to remove one or `wtfu stop` to cancel everything. Numbers change after removal.

![Ringing with the local date and time](docs/ring.png)

## Let an agent stop the noise

Arm with `wtfu 10:00 --agent`. Add this to a trusted local MCP client, using an absolute path if needed.

```json
{"mcpServers":{"wtfu":{"command":"wtfu","args":["mcp"]}}}
```

The stdio tool `stop_alarm` dismisses all currently ringing, opted-in alarms. Future alarms stay armed. No port or remote token. The OS account is the trust boundary. Any process running as you can also use the local CLI. Keep tool approval on.

## Before you sleep

- Leave the process running and the computer awake. Closing the terminal can interrupt it. Run `wtfu resume` to recover an interrupted batch from `$XDG_STATE_HOME/wtfu` (default `~/.local/state/wtfu`). One batch per state directory.
- Times resolve to the next local occurrence at arm time, then stay fixed in UTC. Repeated times use the next future occurrence. A missing DST time raises an error.
- Sleep through a deadline and the process rings only for the remainder of its ten-minute window on wake. It cannot power on a computer. No autostart or recurring schedule.
- Uses the default audio output and respects mute and system volume. Linux only. macOS and Windows are unsupported.

## Desktop launcher

With `wtfu` on your desktop session’s PATH, run these from the extracted release or checkout.

```sh
install -Dm644 assets/wtfu.png ~/.local/share/icons/hicolor/512x512/apps/wtfu.png
install -Dm644 wtfu.desktop ~/.local/share/applications/wtfu.desktop
```

The launcher opens your terminal. If your desktop cannot find Cargo’s bin directory, replace both `Exec=wtfu` and `TryExec=wtfu` with the full executable path. Set `NO_COLOR=1` for monochrome blocks. Use a truecolor terminal for the smoothest pulse.

## Verify

```sh
cargo test --locked
cargo build --locked
python3 tests/smoke.py target/debug/wtfu
```

The Linux smoke test uses a temporary state directory, a pseudoterminal and an ALSA null device. Screenshots above come from the silent demos running in Weston.

## Credits

Digital glyphs and grid adapted from [peaclock](https://github.com/octobanana/peaclock) by Brett Robinson ([MIT](docs/peaclock-LICENSE)). [Rebuild the audio](scripts/mix.py) with Python 3 and eSpeak NG. The embedded PCM contains original effects and synthesized speech. No voice models or ringtone recordings ship with the program.

The [MIT license](LICENSE) covers the code and generated sound pack. The supplied [logo](assets/wtfu.png) is separate artwork.
