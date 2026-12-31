[English](README.md) | [**Русский**](README.ru.md) | [简体中文](README.zh-CN.md)

# Wake the Fuck Up <img src="assets/wtfu.png" width="96" align="middle" alt="">

[![License: MIT](https://img.shields.io/badge/License-MIT-6B7280?style=flat-square)](LICENSE)
[![Rust: 1.89+](https://img.shields.io/badge/Rust-1.89%2B-285e84?style=flat-square&logo=rust&logoColor=white)](Cargo.toml)
[![Release: v0.1.0](https://img.shields.io/badge/Release-v0.1.0-18785A?style=flat-square&logo=github&logoColor=white)](https://github.com/romantrnt/wtfu/releases/tag/v0.1.0)
[![Linux: x86_64](https://img.shields.io/badge/Linux-x86__64-584096?style=flat-square&logo=linux&logoColor=white)](https://github.com/romantrnt/wtfu/releases/download/v0.1.0/wtfu-0.1.0-linux-x86_64.tar.gz)
[![CI](https://github.com/romantrnt/wtfu/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/romantrnt/wtfu/actions/workflows/ci.yml)

**Wake The Fuck Up** — автономный будильник для терминала Linux. В одном окне помещается до 20 будильников. У каждого свой отсчёт в часах и минутах.

<a id="tui"></a>

## Четыре будильника в одном окне

![Первому будильнику остался час](docs/grid.png)

Когда остаётся **01:00**, цифры краснеют. При изменении размера окна сетка перестраивается. Если места мало, вместо крупных блоков появляются обычные цифры.

<p align="center">
  <a href="https://github.com/romantrnt/wtfu/releases/download/v0.1.0/WTFU-demo.mp4"><img src="docs/demo.gif" width="480" alt="Настройка четырёх будильников, отсчёт и отключение звонка"></a>
</p>

[**Скачать демо со звуком**](https://github.com/romantrnt/wtfu/releases/download/v0.1.0/WTFU-demo.mp4) · MP4 · 00:40 · Отсчёт ускорен. Звук начинается на 00:22.

<a id="try-it"></a>

## Сначала без звука

Скачайте [wtfu-0.1.0-linux-x86_64.tar.gz](https://github.com/romantrnt/wtfu/releases/download/v0.1.0/wtfu-0.1.0-linux-x86_64.tar.gz) и [SHA256SUMS](https://github.com/romantrnt/wtfu/releases/download/v0.1.0/SHA256SUMS) в одну папку. Для запуска нужны Linux x86_64, glibc и libasound. Голоса и эффекты уже внутри.

```sh
sha256sum -c SHA256SUMS
tar xzf wtfu-0.1.0-linux-x86_64.tar.gz
cd wtfu-0.1.0-linux-x86_64
./wtfu demo grid
./wtfu
```

После распаковки первая команда показывает 12-секундное демо без звука. Вторая открывает настройку. Введите четыре цифры. **+** добавляет время, **Del** отменяет последнее добавление, **Enter** запускает все будильники, **Esc** выходит.

Для **проверки звука** сначала убавьте громкость. Команда `./wtfu test` проиграет три секунды. В следующих примерах программа доступна через PATH.

## Запуск по местному времени

```sh
wtfu 07:00 07:30 08:15 09:00
```

| Действие | В окне | Из другого терминала |
| --- | --- | --- |
| Выбрать | **Tab** | `wtfu status` показывает номера |
| Снять один | **Enter** | `wtfu stop 2` снимает второй |
| Снять все | **Esc**, **q** или **Ctrl-C** | `wtfu stop` |

Без выбора **Enter** выключает первый звонящий будильник. Если пока тихо, снимает ближайший. После удаления номера меняются. Отложить звонок нельзя.

![Звонок с местной датой и временем](docs/ring.png)

В ноль цифры пульсируют над датой и временем. Звон, синтетический лай и зуммер накладываются на голоса на русском, английском и китайском. В 10 утра сначала прозвучит время на всех трёх языках. Одновременные звонки делят один аудиопоток. Системная громкость и режим без звука не меняются.

## Если компьютер уснул

Оставьте программу запущенной и отключите сон компьютера. WTFU сам его не разбудит. Если звонок назначен на 07:00, а компьютер проснулся в 07:07, останется три минуты. В 07:10 звонок завершится.

- Будильник одноразовый. При запуске программа выбирает ближайшее наступление местного времени и фиксирует его в UTC. При переводе часов назад выбирается ближайший будущий вариант, несуществующее время вызывает ошибку.
- `wtfu 07:00 --headless` работает без интерфейса на переднем плане. Закрытие терминала может прервать процесс.
- `wtfu resume` восстанавливает прерванный набор. В `$XDG_STATE_HOME/wtfu` (обычно `~/.local/state/wtfu`) хранится один набор. Автозапуска нет.

<a id="mcp"></a>

## Отключение через локальный MCP

Нажмите **a** в настройке или запустите `wtfu 07:00 --agent`. Добавьте в доверенный локальный клиент MCP следующий блок.

```json
{"mcpServers":{"wtfu":{"command":"wtfu","args":["mcp"]}}}
```

Инструмент `stop_alarm` через stdio выключает только уже звонящие будильники с разрешённым управлением. Будущие остаются включёнными. Сетевой порт не открывается. Доступ ограничен учётной записью ОС. Любой процесс от вашего имени также может вызвать CLI. Оставьте подтверждение вызовов включённым.

## Сборка

Нужны стабильный Rust 1.89+ и заголовки ALSA. Для Debian и Ubuntu установите `build-essential pkg-config libasound2-dev`. Windows и macOS не поддерживаются.

```sh
git clone https://github.com/romantrnt/wtfu.git
cd wtfu
cargo install --locked --path .
```

[Ярлык и тесты](README.md#desktop-launcher) · [Генератор звука на Python и eSpeak NG](scripts/mix.py) · [MIT](LICENSE)

Цифры и сетка адаптированы из [peaclock](https://github.com/octobanana/peaclock) Бретта Робинсона ([MIT](docs/peaclock-LICENSE)). [Логотип](assets/wtfu.png) распространяется отдельно от лицензии на код.
