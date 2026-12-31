[English](README.md) | [Русский](README.ru.md) | [**简体中文**](README.zh-CN.md)

# Wake the Fuck Up <img src="assets/wtfu.png" width="96" align="middle" alt="">

[![License: MIT](https://img.shields.io/badge/License-MIT-6B7280?style=flat-square)](LICENSE)
[![Rust: 1.89+](https://img.shields.io/badge/Rust-1.89%2B-285e84?style=flat-square&logo=rust&logoColor=white)](Cargo.toml)
[![Release: v0.1.1](https://img.shields.io/badge/Release-v0.1.1-18785A?style=flat-square&logo=github&logoColor=white)](https://github.com/romantrnt/wtfu/releases/tag/v0.1.1)
[![Linux: x86_64](https://img.shields.io/badge/Linux-x86__64-584096?style=flat-square&logo=linux&logoColor=white)](https://github.com/romantrnt/wtfu/releases/download/v0.1.1/wtfu-0.1.1-linux-x86_64.tar.gz)
[![CI](https://github.com/romantrnt/wtfu/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/romantrnt/wtfu/actions/workflows/ci.yml)

**Wake The Fuck Up** 是一款离线 Linux 终端闹钟。一个窗口可放置最多 20 个闹钟，每格显示距离响铃还剩多少小时和分钟。

<a id="tui"></a>

## 一个窗口，四个闹钟

![第一个闹钟还剩一小时](docs/grid.png)

倒计时到 **01:00** 时数字变红。改变窗口大小，网格会自动重排。空间不足时改用普通数字。

<p align="center">
  <a href="https://github.com/romantrnt/wtfu/releases/download/v0.1.0/WTFU-demo.mp4"><img src="docs/demo.gif" width="480" alt="设置四个闹钟、查看倒计时并关闭响铃"></a>
</p>

[**下载有声演示**](https://github.com/romantrnt/wtfu/releases/download/v0.1.0/WTFU-demo.mp4) · MP4 · 00:40 · 倒计时已加速。声音从 00:22 开始。

<a id="try-it"></a>

## 先静音试用

把 [wtfu-0.1.1-linux-x86_64.tar.gz](https://github.com/romantrnt/wtfu/releases/download/v0.1.1/wtfu-0.1.1-linux-x86_64.tar.gz) 和 [SHA256SUMS](https://github.com/romantrnt/wtfu/releases/download/v0.1.1/SHA256SUMS) 下载到同一目录。需要 Linux x86_64、glibc 和 libasound。语音和音效已内置。

```sh
sha256sum -c SHA256SUMS
tar xzf wtfu-0.1.1-linux-x86_64.tar.gz
cd wtfu-0.1.1-linux-x86_64
./wtfu demo grid
./wtfu
```

解压后，第一条命令播放 12 秒静音演示，第二条打开设置。输入四位数字，按 **+** 添加时间，**Del** 撤销上一次添加，**Enter** 启动全部闹钟，**Esc** 退出。

**试听**前请调低音量，再运行 `./wtfu test` 播放三秒。以下示例假定 PATH 中已有 `wtfu`。

## 按本地时间启动

```sh
wtfu 07:00 07:30 08:15 09:00
```

| 操作 | 键盘 | 另一个终端 |
| --- | --- | --- |
| 选择 | **Tab** | `wtfu status` 列出当前编号 |
| 关闭一个 | **Enter** | `wtfu stop 2` 关闭第二个 |
| 全部关闭 | **Esc**、**q** 或 **Ctrl-C** | `wtfu stop` |

未选中时，**Enter** 关闭首个正在响铃的闹钟。若没有响铃，会取消最近的闹钟。删除后编号会改变。没有贪睡功能。

![响铃时显示本地日期和时间](docs/ring.png)

倒计时归零时，红色数字在日期和时间上方缓慢缩放。铃声、合成犬吠和蜂鸣声与中、英、俄三种语音交织。上午十点的闹钟会先用三种语言报时。同时响铃只用一个音频流。程序不会更改系统音量或静音状态。

## 为每个闹钟单独混音

```sh
wtfu --mix chime.mp3 --mix voice.wav
wtfu 07:30 --mix chime.mp3 --duration 90
wtfu demo --pulse
```

在设置中按 **m**。用 **↑/↓** 选择一行，**←/→** 调节，**0** 开关音轨。按 **Enter** 保存，**Esc** 放弃。按 **+** 保存当前时间和混音，再调整下一个闹钟。仅按 **t** 才会试听三秒，请先调低音量。

- 可分别调节语音、铃声、犬吠、蜂鸣声、两条自选音轨和总音量。同时响铃时共用峰值限制器。
- 选择语言、男声或女声。语音可按顺序循环，也可在开始响铃时打乱顺序。关闭叠加后，启用的音轨每三秒轮换一次。
- 默认最长响铃 600 秒，可在混音器或通过 `--duration` 设为 15 至 600 秒。
- 使用普通文件，不接受符号链接。支持 MP3 和 PCM WAV，单声道或立体声，8–192 kHz，时长 0.1 至 120 秒，每个文件最大 16 MiB。每组共用两条自选音轨，各闹钟可独立调节音量。本地仅保存路径和设置。恢复时如果文件缺失，将使用内置音效。

设置中按 **p** 切换背景渐变，默认关闭。启用 `--pulse` 后，响铃背景在六秒内从黑色渐变到白色再返回黑色。`--reduce-motion` 或 `REDUCE_MOTION=1` 可关闭渐变和数字动画。`wtfu demo --pulse` 为静音演示。

## 电脑休眠会怎样？

请保持程序运行和电脑唤醒。WTFU 无法唤醒电脑。使用默认时长时，若闹钟设在 07:00，而电脑在 07:07 恢复，闹钟只会响三分钟，到 07:10 自动停止。

- 闹钟为一次性。启动时选取下一个本地时刻，随后固定为 UTC。夏令时切换中遇到重复时间时选最近的未来时刻，遇到不存在的时间则报错。
- `wtfu 07:00 --headless` 在前台运行，不显示界面。关闭终端可能会中断进程。
- `wtfu resume` 恢复中断的闹钟。每个 `$XDG_STATE_HOME/wtfu` 目录（默认为 `~/.local/state/wtfu`）保存一组闹钟，不会自动重启。

<a id="mcp"></a>

## 可选的本地 MCP 控制

在设置中按 **a**，或运行 `wtfu 07:00 --agent`。将以下配置加入受信任的本地 MCP 客户端。

```json
{"mcpServers":{"wtfu":{"command":"wtfu","args":["mcp"]}}}
```

`stop_alarm` 通过 stdio 关闭已授权且正在响铃的闹钟，保留尚未到点的闹钟。程序不监听网络端口。访问权限由操作系统账号决定。同一账号下的进程也可以调用本地 CLI。建议保留工具调用确认。

## 从源码构建

需要稳定版 Rust 1.89 以上和 ALSA 开发包。在 Debian 或 Ubuntu 上先安装 `build-essential pkg-config libasound2-dev`。暂不支持 Windows 和 macOS。

```sh
git clone https://github.com/romantrnt/wtfu.git
cd wtfu
cargo install --locked --path .
```

[桌面启动器和测试](README.md#desktop-launcher) · [用 Python 和 eSpeak NG 生成音效](docs/AUDIO.md) · [MIT](LICENSE)

数字和网格改编自 Brett Robinson 的 [peaclock](https://github.com/octobanana/peaclock)（[MIT](docs/peaclock-LICENSE)）。[图标](assets/wtfu.png)不在代码许可范围内。
