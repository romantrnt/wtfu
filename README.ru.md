[English](README.md) | [**Русский**](README.ru.md) | [简体中文](README.zh-CN.md)

<img src="assets/wtfu.png" width="246" align="right" alt="WTFU 07:00">

# WTFU — Wake The Fuck Up

[Linux x86_64](https://github.com/romantrnt/wtfu/releases/latest) · [CI](https://github.com/romantrnt/wtfu/actions/workflows/ci.yml) · [MIT](LICENSE)

Будильник для терминала Linux. В последний час цифры краснеют. В ноль включаются сирена, звон, синтетический лай и голоса на русском, английском и китайском.

Установите стабильный Rust 1.89+ и заголовки ALSA (Debian и Ubuntu — `build-essential pkg-config libasound2-dev`). Из каталога проекта запустите `cargo install --locked --path .`.

<br clear="right">

![wtfu demo grid](docs/grid.png)

- `wtfu demo` — 12 секунд без звука. `wtfu test` — 3 секунды со звуком, сначала убавьте громкость.
- `wtfu` — введите четыре цифры. **+** добавляет время, **Del** отменяет последнее добавление, **a** разрешает агенту выключать звонок, **Enter** запускает отсчёт.
- `wtfu 07:30 08:15 10:00` — до 20 разовых будильников в одном окне. **Tab** выбирает, **Enter** снимает выбранный или первый звонящий, иначе ближайший. **Esc** выключает все. Отложить нельзя.
- `wtfu status` показывает номера. `wtfu stop 2` снимает второй, `wtfu stop` — все. После сбоя используйте `wtfu resume`.

Оставьте процесс запущенным и компьютер включённым без сна. Время при запуске местное, затем фиксируется в UTC. Через десять минут после назначенного времени звонок прекращается. Системная громкость не меняется. [Настройка MCP и ограничения](README.md#let-an-agent-stop-the-noise).

![wtfu demo](docs/ring.png)
