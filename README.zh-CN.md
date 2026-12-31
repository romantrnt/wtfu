[English](README.md) | [Русский](README.ru.md) | [**简体中文**](README.zh-CN.md)

<img src="assets/wtfu.png" width="246" align="right" alt="WTFU 07:00">

# WTFU — Wake The Fuck Up

[Linux x86_64](https://github.com/romantrnt/wtfu/releases/latest) · [CI](https://github.com/romantrnt/wtfu/actions/workflows/ci.yml) · [MIT](LICENSE)

Linux 终端闹钟。最后一小时数字变红。归零后，铃声、合成犬吠和警报声与中、英、俄三种语音交替响起。

安装稳定版 Rust 1.89 以上和 ALSA 开发包（Debian 或 Ubuntu 使用 `build-essential pkg-config libasound2-dev`）。在项目目录运行 `cargo install --locked --path .`。

<br clear="right">

![wtfu demo grid](docs/grid.png)

- `wtfu demo` 静音预览 12 秒。先调低音量，再用 `wtfu test` 试听 3 秒。
- `wtfu` 输入四位数字。**+** 添加时间，**Del** 撤销上一次添加，**a** 允许智能助手关闭响铃，**Enter** 启动。
- `wtfu 07:30 08:15 10:00` 在一个窗口中设置最多 20 个一次性闹钟。**Tab** 选择，**Enter** 关闭选中的闹钟，默认关闭首个响铃的闹钟或最近的闹钟。**Esc** 关闭全部。没有贪睡功能。
- `wtfu status` 查看编号，`wtfu stop 2` 关闭第二个，`wtfu stop` 关闭全部。进程意外中断后可运行 `wtfu resume`。

请保持程序运行和电脑唤醒。设置时按本地时间计算，之后固定为 UTC 时刻。到点十分钟后自动停止。程序不会更改系统音量。[MCP 配置与限制](README.md#let-an-agent-stop-the-noise)。

![wtfu demo](docs/ring.png)
