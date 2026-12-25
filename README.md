# memfetch

Мемный системный fetch в духе neofetch / fastfetch: определяет дистрибутив Linux,
подменяет его имя на мемный каламбур и выдаёт сатирическое (но безобидное)
описание пользователя этого дистрибутива рядом с системной информацией.

## Возможности

- Определение дистрибутива через `/etc/os-release` с fallback на `/etc/*-release` и эвристики.
- 47 мемных искажений имён дистрибутивов с описаниями (и режим `--safe` / `--mild`).
- ASCII-арт слева, блок метрик справа: **OS** (искажённое), **Host**, **Kernel**, **Uptime**, **Packages**, **Shell**, **WM/DE**, **Memory**.
- Флаг `--distro <name>` для тестирования любого дистрибутива без виртуальной машины.
- JSON-вывод (`--json`).
- Нет сети, телеметрии и `unsafe`.

## Пример вывода

```
   _____
  /     \
 |  D E  |   OS: lesbian (debian)
  \  B I /   Host: ThinkPad X230
   \  A N /   Kernel: 6.8.0-1-amd64
    \_____/   Uptime: 12d 4h 12m
              Packages: 3412 (dpkg)
              Shell: zsh
              WM/DE: i3
              Memory: 3.1 / 15.2 GiB

сатира: «живёт на пакетах трёхлетней давности, но зато всё стабильно, как в аптеке»
```

## Сборка

```bash
cargo build --release
```

Бинарник появится в `target/release/memfetch`.

## Флаги

| Флаг | Описание |
|------|----------|
| `--json`, `-j` | Вывод в формате JSON |
| `--no-roast` | Без сатирического описания |
| `--safe`, `-s` / `--mild` | Смягчённые шутки |
| `--distro`, `-d <имя>` | Подменить идентификатор дистрибутива (для тестов) |
| `--width <колонки>` | Ширина терминала в колонках |

Примеры:

```bash
./target/release/memfetch
./target/release/memfetch --distro arch --safe
./target/release/memfetch --json --distro nixos
./target/release/memfetch --no-roast --width 120
```

## Тесты

```bash
cargo test
```

Покрыты парсер `/etc/os-release` и словарь мемов (`src/memes.rs`).
