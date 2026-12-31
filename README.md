[**English**](README.md) | [Русский](README.ru.md) | [简体中文](README.zh-CN.md)

# Wake the Fuck Up <img src="assets/wtfu.png" width="96" align="middle" alt="">

[![License: MIT](https://img.shields.io/badge/License-MIT-6B7280?style=flat-square)](LICENSE)
[![Rust: 1.89+](https://img.shields.io/badge/Rust-1.89%2B-285e84?style=flat-square&logo=rust&logoColor=white)](Cargo.toml)
[![Release: v0.1.1](https://img.shields.io/badge/Release-v0.1.1-18785A?style=flat-square&logo=github&logoColor=white)](https://github.com/romantrnt/wtfu/releases/tag/v0.1.1)
[![Linux: x86_64](https://img.shields.io/badge/Linux-x86__64-584096?style=flat-square&logo=linux&logoColor=white)](https://github.com/romantrnt/wtfu/releases/download/v0.1.1/wtfu-0.1.1-linux-x86_64.tar.gz)
[![CI](https://github.com/romantrnt/wtfu/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/romantrnt/wtfu/actions/workflows/ci.yml)

**Wake The Fuck Up** is an offline alarm clock for the Linux terminal. Set up to 20 alarms in one window. Each tile shows the hours and minutes left until its own deadline.

<a id="tui"></a>

## Four alarms, one window

![Four countdowns, one in its last hour](docs/grid.png)

The first alarm has an hour left. At **01:00** its digits turn red. Resize the terminal and the grid rearranges itself. Small tiles fall back to plain text.

<p align="center">
  <a href="https://github.com/romantrnt/wtfu/releases/download/v0.1.0/WTFU-demo.mp4"><img src="docs/demo.gif" width="480" alt="Setting four alarms, watching the countdown and dismissing a ringing alarm"></a>
</p>

[**Download the demo with sound**](https://github.com/romantrnt/wtfu/releases/download/v0.1.0/WTFU-demo.mp4) · MP4 · 00:40 · The countdown is sped up. Audio starts at 00:22.

<a id="try-it"></a>

## Try it without making a sound

Download [wtfu-0.1.1-linux-x86_64.tar.gz](https://github.com/romantrnt/wtfu/releases/download/v0.1.1/wtfu-0.1.1-linux-x86_64.tar.gz) and [SHA256SUMS](https://github.com/romantrnt/wtfu/releases/download/v0.1.1/SHA256SUMS) into the same directory. The x86_64 binary needs glibc and libasound. The voices and effects are built in.

```sh
sha256sum -c SHA256SUMS
tar xzf wtfu-0.1.1-linux-x86_64.tar.gz
cd wtfu-0.1.1-linux-x86_64
./wtfu demo grid
./wtfu
```

The first command after extraction runs a silent 12-second preview. The second opens setup. Enter four digits, press **+** to queue another time, then **Enter** to arm the batch. **Del** undoes the last addition. **Esc** leaves setup.

For a three-second **audible** test, lower the volume first and run `./wtfu test`. The remaining examples assume `wtfu` is on your PATH.

## Set four local times

```sh
wtfu 07:00 07:30 08:15 09:00
```

| Action | Keyboard | Another terminal |
| --- | --- | --- |
| Inspect the batch | **Tab** selects a tile | `wtfu status` lists current numbers |
| Cancel one | **Enter** | `wtfu stop 2` cancels the second |
| Cancel all | **Esc**, **q** or **Ctrl-C** | `wtfu stop` |

Without a selection, **Enter** dismisses the first ringing alarm or cancels the earliest pending one. Numbers change after removal. There is no snooze.

![A ringing alarm with the local date and time](docs/ring.png)

At zero, the digits pulse above the local date and time. Bells, synthetic barks and a buzzer overlap voices in English, Mandarin and Russian. A 10 AM alarm opens with the time in all three languages. Simultaneous alarms share one audio stream. System volume and mute stay untouched.

## Mix each alarm

```sh
wtfu --mix chime.mp3 --mix voice.wav
wtfu 07:30 --mix chime.mp3 --duration 90
wtfu demo --pulse
```

Press **m** during setup. **↑/↓** select a row, **←/→** adjust it and **0** toggles a layer. **Enter** saves, **Esc** discards. Press **+** to queue that time with its own mix, then adjust the next one. Only **t** starts an audible three-second preview. Lower the volume first.

- Set the level of voices, bell, barks, buzzer, two optional tracks and the master. Simultaneous alarms share a peak-limited output.
- Choose a language and male or female variants. Loop in order or shuffle at ring start. With overlap off, enabled layers take turns in three-second slots.
- The ringing window defaults to 600 seconds. Choose 15–600 seconds in the mixer or with `--duration`.
- Use regular files, no symlinks. MP3 and PCM WAV are supported, mono or stereo at 8–192 kHz, 0.1–120 seconds and up to 16 MiB each. Both tracks are shared across the batch with individual levels per alarm. Only paths and settings are stored privately. If a file is missing on resume, the built-in mix takes over.

**p** toggles the background pulse in setup. It starts off. With `--pulse`, the background fades from black to white and back over six seconds while ringing. `--reduce-motion` or `REDUCE_MOTION=1` disables both animation and pulse. The demo above is silent.

## What happens if the computer sleeps?

Keep the process running and the computer awake. WTFU cannot wake a sleeping machine. With the default duration, an alarm due at 07:00 rings for three minutes if the computer resumes at 07:07. By 07:10 the window has closed.

- Each alarm fires once. Local times resolve to the next occurrence and stay fixed in UTC. A repeated time uses the next future occurrence. A missing DST time raises an error.
- `wtfu 07:00 --headless` runs in the foreground without a UI. Closing the terminal may interrupt it.
- `wtfu resume` recovers an interrupted batch. One batch lives in `$XDG_STATE_HOME/wtfu` (default `~/.local/state/wtfu`). No automatic restart.

<a id="mcp"></a>

## Optional local MCP control

Press **a** in setup or arm with `wtfu 07:00 --agent`. Add the following to a trusted local MCP client.

```json
{"mcpServers":{"wtfu":{"command":"wtfu","args":["mcp"]}}}
```

The stdio tool `stop_alarm` dismisses only currently ringing, opted-in alarms. Future alarms stay armed. The OS account is the trust boundary. Any process running as you can also use the local CLI. Keep tool approval on. No network listener is required.

## Build from source

Use stable Rust 1.89+ and ALSA development headers. On Debian or Ubuntu install `build-essential pkg-config libasound2-dev` first. Windows and macOS are unsupported.

```sh
git clone https://github.com/romantrnt/wtfu.git
cd wtfu
cargo install --locked --path .
```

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

Digital glyphs and grid adapted from [peaclock](https://github.com/octobanana/peaclock) by Brett Robinson ([MIT](docs/peaclock-LICENSE)). [Rebuild the audio](docs/AUDIO.md) with Python 3 and eSpeak NG. The embedded PCM contains original effects and synthesized speech. No voice models or ringtone recordings ship with the program.

The eSpeak NG waveform can vary slightly between runs. The [MIT license](LICENSE) covers the code and generated sound pack. The supplied [logo](assets/wtfu.png) is separate artwork.
