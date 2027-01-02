# Prisma

[Português](README.md) · **English**

A taskbar, launcher and panels for Windows 11, written in Rust.

> Prisma speaks English and Brazilian Portuguese. It follows Windows; to choose, go to Personalize, General, Language, or use the switch on the installer's first screen.

- Capsule taskbar with music, PC status and clock; it can hide itself
- Four bar formats, five sizes, and your choice of icon spacing and corners; icons swell in a wave under the mouse and reflect at the base, as on macOS
- Each icon can be dragged to a new spot on its own, and the order is remembered
- The bar comes and goes with animation: closing to the center and opening from it, sliding, cascading or fading
- Groups: several apps in a single icon (right-click an app, Add to a group)
- A Mac-style menu bar at the top with the menus of the program in use; programs without a classic menu get Edit, View and Window
- Quick look: press Space on a file selected in File Explorer to see its picture, text or details
- Its own tray under the bar's arrow: icons of background programs, with click, double-click and each one's menu, without bringing the Windows taskbar back
- The music panel rises when you hover over music on the bar (can be turned off)
- Dynamic island at the top, bottom or sides of the screen; drag it to pick the spot along that edge, in four styles (glass, black, colorful and neon), three shapes and three resting modes
- Without the island, the media card holds everything: music, timer, copied text, tasks, notifications, calendar and alerts
- The customization center is an ordinary window: you can move and minimize it, and it only closes when you want
- Call panel: time, sound levels, microphone, sound, open and hang up, and which devices to speak and listen through
- Live window previews when you hover over an open app, and stacked icons showing who sent notifications
- Tools: window snapping wheel (Win+Alt+J), copy text from the screen (Win+Alt+O), color picker (Win+Alt+P) and copy history (Win+Alt+V, off by default)
- 141 widgets (clocks, weather, tasks, timer, system, markets, news...), 18 of them drawn right on the bar, and a hub that brings the main ones together
- Widget stacks: several in the same spot, rotating on their own or with the mouse wheel
- QR codes for any text, made on your PC (`qr` in the search), and icon badges with the number of notifications
- 47 themes and any accent color, including colors taken from your wallpaper; panels with your choice of finish, outline and corners, and a family of 15 mouse pointers in four shapes
- Shelf: drop files on the bar and drag them wherever you need; dropped on a program, they open in it
- Pixel art pets that stroll along the bar: Kiko, Boba, Byte, Mochi and Puff, with your choice of number, size, walking and gestures. Click for the gesture, drag to move, right-click for the menu
- A customization center with every setting, a preview of the bar and of each animation, search and sliding pages
- Launcher on the Windows key, with the apps you use most and your spaces
- Its own search, from the bar's magnifier or Win+S: apps, files, Windows settings, math and units ("10 km in mi") in a single field; "kill" and a name closes a program
- Search commands: "20 minutes" starts a timer, "focus 25" starts a focus session, "remind me to call Ana tomorrow 3pm" adds a task, "!yt lofi" searches YouTube
- Focus that helps: apps marked "Wait during focus" stay minimized until the end
- Text clean-up for what you copy: strip spaces and lines, change case, clean links, tidy JSON and more
- Downloads organizer by type, which shows what will change first, never replaces a file and can undo the last run
- Look code: copy the look of your bar as a short text and share it with someone else
- Alt+Tab in 9 styles, filtered by what you type, quick panel, and windows arranged in four layouts (repeat Ctrl+Alt+T) or automatically
- Spaces: Win+Ctrl+Alt+1 to 9 opens a set of programs and pages, each in its place; Win+Ctrl+Alt+0 brings back the last session
- Notes in folders, notebooks with pages, a daily calendar with repeating reminders and a calculator
- Bar at the bottom, at the top or upright on the left or right of the screen; when horizontal, it has draggable sections, per-app volume and downloads in progress
- Song lyrics, from your own .lrc files or, if you turn it on, from the internet
- Windows notifications in the island: they show for a few seconds, one at a time, and a click opens the message. Calls and alarms with buttons go back to the side of the screen after a few seconds, so you can answer
- Clock panel (click it or press Win+N) with notifications, the calendar and focus time
- Verification codes from notifications in large digits, with a copy button (nothing is saved or sent; it respects Do not disturb; turn it off in Personalize, Alerts)

With a panel open, F1 shows every shortcut.

## Install and update

1. Download `prisma.exe` from the [latest release](https://github.com/cleyziz1/prisma/releases/latest) and open it.
2. The first time, it explains what it does. Nothing on your PC changes until you accept. Click **Get started**.
3. Pick the bar format and the theme, with a live preview, and click **Install**. It goes into your own programs folder and never asks for administrator rights.
4. Click **Open Prisma**. It takes the place of the Windows taskbar while it is open; when you exit, the taskbar comes back.

If you would rather not install it, choose **Use without installing** and keep the file in a folder of its own.

Windows may show "Windows protected your PC", because the file is not digitally signed. Download it only from this repository's releases. To check it, compare the result of this command with the SHA-256 on the release page:

```powershell
Get-FileHash .\prisma.exe
```

**Exit:** Personalize, General, Quit.

**Uninstall:** Personalize, General, Uninstall. This also works if you use Prisma without installing it or came from a version before 0.9.0, which Windows doesn't list. An installed Prisma can also be removed in Windows Settings, Apps, Installed apps. You can keep your settings and notes.

**Update:** Prisma tells you when a new version is out and replaces itself with one click; in Personalize, General, you can make it automatic or turn it off.

## Build

You need Rust with the `stable-x86_64-pc-windows-gnu` toolchain.

```powershell
powershell -ExecutionPolicy Bypass -File .\compilar.ps1
```

`prisma.exe` appears in this folder. If Prisma is open, close it first with `.\prisma.exe --sair`.

## Store package

`.\empacotar.ps1` builds the MSIX package for the Microsoft Store; the submission steps are in [loja/ENVIO.en.md](loja/ENVIO.en.md). The icons come from the drawing of the symbol itself: `cargo test --release gerar_icones -- --ignored`.

## Commands

With Prisma open, `prisma.exe` accepts these, among others:

| Command | What it does |
| --- | --- |
| `--launcher` | Opens the launcher |
| `--busca` | Opens search |
| `--rapido` | Opens the quick panel |
| `--central` | Opens the widget hub |
| `--config` | Opens the settings |
| `--widgets` | Opens the widgets page |
| `--widget=clima` | Opens one widget, here the weather |
| `--pets` | Opens the pets page |
| `--organizar` | Arranges the windows |
| `--atualizar` | Checks for a new version |
| `--sair` | Exits |

## Personal files

`prisma.cfg` (settings), `prisma-dados.txt` (bar groups and icon order, tasks, reminders, notebooks, city and, with a screen time widget on the bar, today's minutes in each program), `prisma-notas` (your notes, as .txt) and `prisma-espacos.txt`, `prisma-sessao.txt` and `prisma-ontem.txt` (programs in your spaces and sessions) sit next to the executable (in the Store package, in the app's data folder) and are not part of the repository.

## Notifications

Prisma reads notifications in memory to show them; nothing is saved or sent. They must be turned on in Windows Settings, and Do not disturb and banners turned off per program still apply. In Personalize, Alerts, you can keep them in the panel only or go back to the Windows way.

## Screen tools and calls

Text is read by the reader built into Windows, on your own PC, and the picture of the screen only exists in memory while the tool is open. Copy history also stays only in memory and skips what password managers mark as secret. Hanging up presses the program's own button; if it can't be found, Prisma shows that program's window.

## Internet

The full list of what is read and sent is in [PRIVACY.md](PRIVACY.md).

Every 10 minutes Prisma asks GitHub for the latest version and, if there is one, shows what changed and the install button. You can turn this off in Personalize, General.

Widgets only go online while in use: Open-Meteo (weather), Yahoo Finance (quotes), g1 and ge (Brazilian news, in Portuguese). Song lyrics are off by default; when on, they send the title and artist to lrclib.net. HD covers are on by default: while a video plays in the browser, its title is sent to YouTube to look for the large picture. Turn it off in Personalize, Bar shape.

## Credits

The colors of 18 themes and the idea for the widgets come from [Solis](https://github.com/canraenn9/solis) (GPL-3.0). Prisma's code is its own. The look was inspired by the Refract project. Some feature ideas came from [ChalzDock](https://github.com/chals1029/ChalzDock), [PixelPerch](https://github.com/Rover1218/PixelPerch), [Muelle](https://github.com/crafter-station/Muelle) and [Pilune](https://junndung.github.io/pilune/), without using their code.
