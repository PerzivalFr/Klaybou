<p align="center"><img src="docs/banner.webp" alt="Klaybou and its friends Bip, Caramel, Filou, Bouh, Banjo and Mochi: your AI coding sessions, without leaving your game" width="100%"></p>

<p align="center">
A small overlay that shows what Claude Code, Codex, Gemini and Vibe are doing while you play or work in something else.<br>
See who is working, who is done and who needs you, then answer by voice or text.
</p>

<p align="center">
<b>Windows · macOS · Linux</b><br>
<a href="https://klaybou.wh-web.fr/en/"><b>Website</b></a> · <a href="#install">Install</a> · <a href="#what-you-can-do">What you can do</a> · <a href="#make-it-yours">Make it yours</a> · <a href="#what-works-where">What works where</a> · <a href="#privacy">Privacy</a> · <a href="README.fr.md">Français</a>
</p>

<p align="center">
<a href="https://github.com/PerzivalFr/klaybou/releases/latest/download/Klaybou.exe"><b>Download for Windows</b></a> ·
<a href="https://github.com/PerzivalFr/klaybou/releases/latest/download/Klaybou-macos-arm64.zip"><b>Mac (Apple silicon)</b></a> ·
<a href="https://github.com/PerzivalFr/klaybou/releases/latest/download/Klaybou-macos-x64.zip"><b>Mac (Intel)</b></a> ·
<a href="https://github.com/PerzivalFr/klaybou/releases/latest/download/Klaybou-linux-x64.tar.gz"><b>Linux</b></a> ·
<a href="https://github.com/PerzivalFr/klaybou/releases/latest/download/Klaybou-linux-arm64.tar.gz"><b>Linux (ARM)</b></a>
</p>

<p align="center"><img src="docs/demo.webp" alt="A task finishes, another session asks a question, you answer it, call it, and look at the list" width="100%"></p>

> Made by a Claude Code user who wanted to keep an eye on their sessions without leaving their game. Independent project, not made, endorsed or supported by Anthropic, OpenAI, Google or Mistral AI. Product names belong to their owners.

**Klaybou was rewritten for 1.5, on Windows, macOS and Linux.** The pictures here were made on Windows. macOS and Linux have the same interface, without voice calls and messages for now: see [what works where](#what-works-where).

## Which assistants

| On Windows | Claude Code | Codex | Gemini | Vibe |
|---|---|---|---|---|
| Who is working, who is done | Yes | Yes | Yes | When it is done |
| Tells you it needs you | Yes | Yes | No | Yes |
| Allow or deny a request | Yes | Yes, once you approve Klaybou's hook in Codex | No | In Vibe |
| Pick an answer to a question | Yes | In Codex | No | In Vibe |
| Written messages and voice calls | Yes | Yes | No | No |
| Tokens | Yes | Yes | No | No |
| Usage limit | 5 hours and week | 5 hours and week | No | Month |

Each one can be turned off in the settings. Klaybou never reads your Gemini chats, only whether the app is answering.

## What you can do

<table>
<tr>
<td width="50%" valign="top"><img src="docs/ask.webp" alt="A question from Claude with its three choices"><br><b>Answer in one click</b><br>The question opens over your game with its choices. Click one, tick several, or skip it: the next one follows.</td>
<td width="50%" valign="top"><img src="docs/list.webp" alt="The list of sessions, Claude Code and Codex side by side"><br><b>See every session</b><br>Click the bar: who is working, since when, on which assistant, and how much of your limit is used.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="docs/call.webp" alt="A voice call with a session"><br><b>Answer by voice</b><br>Call any session. Say “that's all”, or stop talking for 30 seconds, and it hangs up.</td>
<td width="50%" valign="top"><img src="docs/write.webp" alt="A message being written to a session"><br><b>Or in writing</b><br>Send a message from the overlay and read the reply in the same place.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="docs/permit.webp" alt="A permission request with the whole command"><br><b>Allow or deny</b><br>You read the whole command before you answer. Klaybou never decides for you.</td>
<td width="50%" valign="top"><img src="docs/change.webp" alt="A file change with added and removed lines"><br><b>Check a change</b><br>Added lines in green, removed lines in red. When a request can't be shown in full, Klaybou offers to open the session instead.</td>
</tr>
</table>

Not in the mood? The bell in the bar turns off cards and ringtones. The mascot stays, and so does the count.

### See the result without switching windows

Ask for a picture of the result or for the code, and it opens right there. Say "looks good" to close it and keep talking.

<p align="center"><img src="docs/picture.webp" alt="A picture shared by Claude during a call" width="100%"></p>

| During a call, say | What happens |
|---|---|
| "How's it going?" | It tells you what is done and what is left |
| "Show me a picture of the result" | It opens large in Klaybou |
| "Show me the code" | You read it without leaving your game |
| "Good, go ahead and push" | It does it: in a call, you can ask for anything |
| "Looks good" | Closes the picture, and the call goes on |
| "That's all" | Hangs up |
| Nothing for 30 seconds | It hangs up by itself, after a 10-second countdown |

## See your limits coming

How much of your 5 hours and of your week is used, and when it starts again, for each assistant that tells. Klaybou warns you at 80% and 95%, then when you are blocked, then when you can go on. You choose which warnings you want, per assistant.

<p align="center"><img src="docs/limits.webp" alt="Usage limits of Claude Code, Codex and Vibe" width="90%"></p>

## Count your tokens, level up

One window for today, the last 7 days, the last 30 days or everything, by session or by model, for Claude Code and Codex. It also shows what that would cost at public API prices, in euros or dollars. With a subscription this is not what you pay, and you can hide it.

<table>
<tr>
<td width="50%" valign="top"><img src="docs/tokens.webp" alt="Tokens per day and per session"><br><b>Usage</b></td>
<td width="50%" valign="top"><img src="docs/trophies.webp" alt="The thirty trophies, six of them unlocked"><br><b>Thirty trophies to unlock</b></td>
</tr>
</table>

The more you use, the further it goes. Here are ten of the thirty levels.

<p align="center"><img src="docs/levels.webp" alt="Ten of the thirty levels, from a little sprout to the god of tokens" width="100%"></p>

### Share your week

Your day, your week or your month on one card, as a picture or an animated GIF, ready to paste. Your session names are not on it.

<p align="center"><img src="docs/stats.webp" alt="Animated card: hours of work, tokens, requests, chats, peak hour and longest task" width="46%"></p>

## Make it yours

### Pick your mascot

Klaybou has six friends. Each one works, waves, talks, dances and naps in its own way, and has its own accessories. Install them from **Settings > Extensions**.

<p align="center"><img src="docs/cast.webp" alt="Klaybou, Bip, Caramel, Filou, Bouh, Banjo and Mochi, waving then working" width="100%"></p>

### Give it a place to live

Fifteen backdrops, in the same place.

<p align="center"><img src="docs/backdrops.webp" alt="The fifteen backdrops, from the beach to space" width="90%"></p>

### Dress it up

25 colors or your own, 17 full outfits, and 59 accessories to combine for Klaybou alone. In a hurry? Roll the dice.

<p align="center"><img src="docs/looks.webp" alt="Twelve Klaybous with different colors and accessories" width="100%"></p>

<details>
<summary>See all 59 accessories</summary>

<p align="center"><img src="docs/shelf.webp" alt="All 59 accessories, sorted by head, face, body, back and hand" width="100%"></p>

</details>

<table>
<tr>
<td width="50%" valign="top"><img src="docs/themes.webp" alt="Nine ready-made themes and the color controls"><br><b>Colors of the interface</b><br>Nine themes, or your own colors, corners and transparency. If a text became unreadable, Klaybou corrects it.</td>
<td width="50%" valign="top"><img src="docs/mascot.webp" alt="Mascot settings: color, coat, outfits, name and style"><br><b>Its look and its name</b><br>In animated 3D, or as a light 2D drawing that leaves everything to your game.</td>
</tr>
</table>

### Or let it roam

Put the mascot anywhere on the screen, and its cards open next to it. It can also walk around along the bottom. Pick it up and throw it: it bounces.

<p align="center"><img src="docs/free.webp" alt="The mascot standing on its own, with a card next to it" width="80%"></p>

It naps when nothing is going on, dances if music plays while a session works, and celebrates every finished task.

<p align="center"><img src="docs/moments.webp" alt="Klaybou working, napping, dancing, lifting weights and more" width="100%"></p>

### Made your own?

An extension is a folder of pictures and one `extension.json` file, never a program: Klaybou refuses anything else. To offer yours for the catalogue, [fill in this form](https://github.com/PerzivalFr/Klaybou/issues/new?template=extension.yml). Every file is checked by hand first, and not all of them are accepted.

## What works where

| | Windows | macOS | Linux |
|---|---|---|---|
| Claude Code, Codex and Vibe sessions, tokens, levels and trophies | Yes | Yes | Yes |
| Mascots, backdrops, themes, accessories, stats card | Yes | Yes | Yes |
| Opening a session in Claude | Yes | Yes | Yes |
| Seeing Claude's questions and permission requests | Yes | Yes | Yes |
| Answering a question, allowing or denying a request | Yes | Not yet | With [accessibility on](#linux) |
| Usage limits of Claude Code and Codex | Yes | Yes | Yes |
| Gemini, and the limit of Vibe | Yes | Not yet | Not yet |
| Voice calls, messages, shared pictures and code, requests from Codex | Yes | Not yet | Not yet |
| Updating from the app | Yes | Opens the page | Opens the page |
| Keyboard shortcuts | Yes | Not yet | On KDE, for the list and the card |
| Dancing to music | Yes | Spotify and Music | Yes, browsers included |

The macOS and Linux version passes its automated tests on real machines, with a real mouse and keyboard, on macOS and on KDE, Xfce and Openbox. GNOME has not been tried, and nobody has used it day to day yet: reports are welcome.

## Install

### Windows

You need Windows 10 (1809 or later) or Windows 11, and the desktop app of the assistant you use.

1. Download [Klaybou.exe](https://github.com/PerzivalFr/klaybou/releases/latest/download/Klaybou.exe).
2. Open it and choose which assistants to follow, when it should start, where to install it and whether you want the mascot. Then click **Install**. No administrator rights needed. **Just try it** runs it without installing anything.

<p align="center"><img src="docs/install.webp" alt="The install window: assistants to follow, when to start, folder and mascot" width="70%"></p>

The program is not signed, so Windows may show a warning the first time.

### macOS 14 or later

1. Download and unzip [Klaybou-macos-arm64.zip](https://github.com/PerzivalFr/klaybou/releases/latest/download/Klaybou-macos-arm64.zip) (Apple silicon) or [Klaybou-macos-x64.zip](https://github.com/PerzivalFr/klaybou/releases/latest/download/Klaybou-macos-x64.zip) (Intel), and move `Klaybou.app` to Applications.
2. It is not notarized by Apple, so macOS blocks it the first time. Open **System Settings > Privacy & Security**, and choose **Open Anyway**.

### Linux

Download [Klaybou-linux-x64.tar.gz](https://github.com/PerzivalFr/klaybou/releases/latest/download/Klaybou-linux-x64.tar.gz), or [Klaybou-linux-arm64.tar.gz](https://github.com/PerzivalFr/klaybou/releases/latest/download/Klaybou-linux-arm64.tar.gz) for ARM, then:

```sh
tar xzf Klaybou-linux-x64.tar.gz
./klaybou/install.sh
```

It places windows through X11, so on Wayland it needs XWayland.

To answer Claude's questions and permission requests from Klaybou, quit the Claude app and start it with accessibility on:

```sh
env ACCESSIBILITY_ENABLED=1 claude-desktop --force-renderer-accessibility
```

Klaybou then presses the buttons for you, as a screen reader would. It only allows or denies on a card that shows the command you read. With accessibility on, other programs in your session can read and press Claude's buttons too.

### Updating

Your settings and your customized Klaybou are kept. There is no need to uninstall the old version.

- **Windows, from 1.4.4 or older**: open the new `Klaybou.exe` and agree to replace the old one. From 1.5 on, a button does it for you, in the list or in **Settings > General**.
- **macOS**: quit Klaybou, then replace `Klaybou.app` in Applications.
- **Linux**: run `install.sh` again, then open Klaybou.

On macOS and Linux, Klaybou tells you when a new version is out and opens its page.

### Uninstalling

Open **Settings > General** and click **Uninstall**, at the bottom. It removes the program, your settings and the downloaded mascots. The ones you made yourself stay in the extensions folder.

## Good to know

On Windows:

- **It clicks inside the Claude and Codex apps for you.** There is no public API for this, so an update of these apps can break calls and messages until Klaybou is updated.
- Exclusive fullscreen games hide it. Use borderless or windowed mode.
- If your game runs as administrator, your shortcuts may not reach Klaybou while you play.

<details>
<summary>How calls work, languages and known limits</summary>

- If you pick a microphone, Klaybou also sets it for the app you call in the Windows volume mixer. Pick the Windows one to undo it.
- During a call or while sending, the app's window is moved off screen, then put back.
- The interface follows your computer's language, or the one you pick: English, French, German, Spanish, Italian, Portuguese, Indonesian, Hindi, Japanese, Korean and Chinese. The texts are in `lang` and `app/lang`: corrections from native speakers are welcome.
- "That's all" and "looks good" work in these eleven languages. Klaybou reads them from the call transcript. While the assistant is busy, that transcript can lag; English and French also use Windows speech recognition, which is instant. In any case, a call ends after 30 seconds of silence.
- The Codex limit is the one written after its last answer. The Vibe one is read in the Vibe app, so its window must be open. Gemini doesn't show its own.
- The cost in euros or dollars uses fixed public API prices and a fixed exchange rate, both from December 2026, so that Klaybou never has to look them up online. The all-time figure is an estimate.

Tested on Windows 11, on one screen at 100% scaling, with the Claude app in French. Several screens, other scaling levels and other languages are handled in the code but have not been tried on a real machine yet. Messages and calls with Codex have been used less than those with Claude.

</details>

## Privacy

Klaybou sends your sessions, messages and settings to nobody, and has no account and no statistics. Here is everything that goes online:

- **GitHub, for updates**: once a day, and when you click **Check**, it asks whether a new version is out. You can turn the daily check off in **Settings > General**.
- **GitHub, for extensions**: the catalogue, when you open the Extensions page, and the ones you install.
- **Your Claude usage**, if you leave **Show the limit** on: Klaybou starts Claude Code, which asks Anthropic with your own sign-in, as its `/usage` command does. It costs no tokens. Klaybou never sees your password or your sign-in.

GitHub sees your IP address, as any website does. macOS and Linux do the same three things.

It reads the session files these tools keep on your computer (`~/.claude`, `~/.codex`, `~/.vibe`), including the transcript of your voice calls, and asks your system whether music is playing. During calls, on Windows, its speech recognition listens locally for the phrases above.

Settings, token counts with the titles of your sessions, and a short log are stored in `%LOCALAPPDATA%\Klaybou` on Windows, `~/Library/Application Support/Klaybou` on macOS and `~/.config/klaybou` on Linux. The log holds times and call steps, not what you say or write.

## Build

<details>
<summary>Build it yourself</summary>

Klaybou is written in [Rust](https://rustup.rs), in `app`.

**Windows**: the script builds the small Codex hook first, then Klaybou.

```powershell
powershell -ExecutionPolicy Bypass -File app\build.ps1
```

**macOS and Linux**: build it, then make the package with Python 3. `.github/workflows/build.yml` shows the exact commands for each system.

The mascot is modeled and animated by `art/claude3d.py` and `art/scenes.py` (the token levels) in [Blender](https://www.blender.org) 5, and `art/pack.py` turns the rendered frames into the sheets in `art/sprites`. The other mascots have their own script next to it. You only need them to change the characters.

</details>

## License

[MIT](LICENSE): use it, change it and share it freely, as long as you keep the license text. It comes without any warranty.

The licenses of the libraries used are in [app/THIRD-PARTY-NOTICES.txt](app/THIRD-PARTY-NOTICES.txt) for Windows, and inside the package for macOS and Linux.
