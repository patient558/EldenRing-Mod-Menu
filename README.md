# Elden Ring — мод-меню

Мод-меню для одиночной игры в отдельном окне (egui), загружается игрой как `dinput8.dll`.
Патч 1.17 (eldenring.exe 2.7.x).

## Состав

| Папка | Что внутри |
|---|---|
| `menu/` | DLL меню: окно, вкладки, работа с игрой (`game.rs`, `event_flags.rs`, `npc.rs`, `flight.rs`) |
| `installer/` | `ER-ModMenu-Setup.exe` — установщик с DLL внутри |
| `crates/er-style/` | общая тема, шрифты, иконки и виджеты |
| `crates/libeldenring/` | адреса и структуры игры из eldenring-practice-tool (AGPL-3.0), без hudhook |
| `data/` | `items.json`, `graces.json`, `npcs.json` — извлечены из файлов игры |
| `tools/` | извлечение данных, сборка релиза, скриншоты предпросмотра |

## Команды

Пересобрать данные из игры (названия RU/EN, описания, типы, благодати, NPC):

```bash
py -P -E tools/extract_names.py "C:/Games/ELDEN RING/Game" data/items.json
```

Предпросмотр окна без игры (имитация игры):

```bash
cargo run -p er-menu --features preview --bin er-menu-preview
```

Релиз для передачи (`dist/ER-ModMenu-v<версия>.zip`):

```bash
powershell -ExecutionPolicy Bypass -File tools/build_release.ps1
```

## Источники

- Адреса структур — [eldenring-practice-tool](https://github.com/veeenu/eldenring-practice-tool) (libeldenring).
- Форматы архивов — SoulsFormatsNEXT, ключи — UXM Selective Unpack.
- Флаги событий: раскладка — fromsoftware-rs, `SetEventFlag` — таблица Hexinton,
  флаги NPC — er-save-manager (Hapfel1) и soulsmods elden-ring-eventparam.
