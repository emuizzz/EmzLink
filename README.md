<p align="center">
  <img src="assets/logo.png" width="108" alt="EmzLink">
</p>

<h1 align="center">EmzLink</h1>

<p align="center">
  Простая оболочка для Windows: <b>zapret</b>, локальный <b>Telegram-прокси</b> и <b>hosts</b> в одном окне.<br>
  Один <code>.exe</code> файл на Rust + Tauri 2 — без установки и лишних файлов.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/version-1.0.0-2d333b?style=flat-square" alt="version">
  <img src="https://img.shields.io/badge/windows-10%20%2F%2011%20x64-2d333b?style=flat-square" alt="windows">
  <img src="https://img.shields.io/badge/zapret-v1%20%26%20v2-2d333b?style=flat-square" alt="zapret">
  <img src="https://img.shields.io/badge/rust-tauri%202-2d333b?style=flat-square" alt="tauri">
</p>

<p align="center">
  <a href="https://github.com/emuizzz/EmzLink/releases/latest"><b>Скачать EmzLink.exe</b></a>
  &nbsp;·&nbsp;
  <a href="https://t.me/EmzProject">Telegram-канал</a>
</p>

---

## Принципы

- **Лёгкость.** Один файл ~6 МБ на Rust + Tauri 2 (системный WebView2).
- **Ничего лишнего.** Только обход, сервисы, диагностика и оформление — без системных твиков и перегруженных вкладок.
- **Полностью бесплатно.** Никаких подписок, ключей, ограничений и платных тарифов.
- **Приватность.** Нет аккаунтов, телеметрии, аналитики и собственных серверов. Сеть используется только для обновлений с GitHub, DoH-резолва при включении `hosts` и локальной проверки доступности сайтов.

---

## Скриншоты

<p align="center">
  <img src="assets/screen-home.jpg" width="49%" alt="Главная — Windows 11">
  <img src="assets/screen-services.jpg" width="49%" alt="Сервисы и Telegram">
</p>
<p align="center">
  <img src="assets/screen-material.png" width="49%" alt="Главная — Material You">
  <img src="assets/screen-zapret.jpg" width="49%" alt="Настройки Zapret">
</p>

---

## Как запустить

1. Скачай **`EmzLink.exe`** со страницы [Releases](https://github.com/emuizzz/EmzLink/releases/latest) *(архивы `Source code` скачивать не нужно)*.
2. Запусти файл — права администратора нужны для драйвера `WinDivert` и записи в `hosts`.
3. Нажми кнопку включения или запусти **«Автоподбор»** справа.

`zapret` уже встроен внутрь `.exe` и при первом запуске сам распакуется в `C:\ProgramData\EmzLink\zapret` — поэтому неважно, в какой папке лежит EmzLink (даже с пробелами или русскими буквами в пути).

> [!NOTE]
> Если антивирус реагирует на `WinDivert64.sys`, добавь `C:\ProgramData\EmzLink` в исключения. Это стандартный драйвер из состава [zapret](https://github.com/bol-van/zapret).

---

## Что умеет

- **Главная.** Одна кнопка вкл/выкл, выдвижная панель стратегий (`ALT`, `FAKE TLS AUTO`, `SIMPLE FAKE` и др.), автоподбор по включённым сервисам и статусы с задержкой.
- **Сервисы.** YouTube, Discord, Twitch, Steam, Roblox *(исправление картинок CDN через DoH)*, Epic Games, HLTV, Modrinth, AnimeOn, Spotify и X.
- **Telegram.** Встроенный локальный прокси `tg-ws-proxy` — включается одной кнопкой, с автозапуском, копированием ссылки и обновлением с GitHub.
- **ИИ и гео-сайты через `hosts`.** Gemini *(через `xbox-dns.ru`)*, ChatGPT, Claude, OpenRouter, Antigravity, Copilot, Notion & Canva *(через EU-прокси `GeoHideDNS`)*. Если прокси временно не отвечает, старый рабочий IP сохраняется из кэша, а рядом отображается статус.
- **Свой сайт.** Вводишь домен — приложение определяет тип блокировки (`OK` / `DPI` / `гео-блок`) и предлагает добавить его в **Zapret** или **Hosts**. Формат `IP домен` поддерживается напрямую.
- **Zapret.** Три пресета (`Стандартный`, `Игры и лаунчеры`, `Максимум`) + ручные `GameFilter` и `IPSet`.
- **Диагностика.** Статус `winws` / `winws2` и `WinDivert`, проверка доступности, лог событий с копированием, отчёт и предупреждения о конфликтующих сервисах и IPv6.
- **Настройки.** 4 темы (`Windows 11`, `Material You`, `Nothing OS`, `Терминал`), автозапуск с Windows, `Auto-Heal`, проверка совместимости, автообновление `zapret` и `tg-ws-proxy`, проверка обновлений `EmzLink.exe` с GitHub.

---

## Если что-то не работает

- **Не открываются Gemini / Claude / OpenRouter** — попробуй отключить *Secure DNS (DoH)* в настройках браузера, иначе браузер игнорирует `hosts`.
- **Раньше стоял другой zapret / обход DPI** — открой `Настройки → Проверка совместимости`. EmzLink найдёт мешающие процессы и службы и остановит их.
- **Нет картинок в Roblox** — включи фикс прямо под переключателем Roblox в разделе «Сервисы» и перезапусти клиент.

---

## Сборка из исходников

Нужны Windows 10/11 и [Rust](https://rustup.rs/):

```bat
source\Build-EmzLink.bat
```

Готовый файл появится в корне папки (`EmzLink.exe`). Скрипт установщика (Inno Setup 6.3+) лежит в [installer/EmzLink.iss](installer/EmzLink.iss).

---

## Благодарности

- [bol-van/zapret](https://github.com/bol-van/zapret) — движок обхода DPI (`winws`, `winws2`, `WinDivert`)
- [Flowseal/zapret-discord-youtube](https://github.com/Flowseal/zapret-discord-youtube) — стратегии и списки
- [Flowseal/tg-ws-proxy](https://github.com/Flowseal/tg-ws-proxy) — прокси для Telegram Desktop
- [Internet-Helper/GeoHideDNS](https://github.com/Internet-Helper/GeoHideDNS) — EU SNI-прокси для гео-доменов

Вопросы и обновления — в [t.me/EmzProject](https://t.me/EmzProject).
