# Changelog

Notable changes are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/).

## Unreleased

### Added

- *Prevent sleep* in the menu (and in the Telegram remote's buttons): the computer no longer
  sleeps on its own while the screen may still turn off, so the remote stays within reach
  and *Keep system awake* can be switched on from afar at any time.
- Mouse macros: when a recording stops, a window on every platform asks what to call it.
  The next free `macro-N` is filled in already; Enter saves the name typed, and Esc or
  "Keep ..." leaves that default. The same window can delete the recording, and
  *Mouse macros > Delete a macro...* removes an existing one, as the Macros page's *Rename or delete* does in
  the Telegram remote.
- The Telegram remote can shut the computer down or restart it (`/shutdown`, `/restart`, or
  the buttons under `/menu`), each after asking once.
- Telegram remote: the menu's choices can be made from a phone through a bot of your own,
  with `/menu`, which shows every setting as buttons. The only other slash commands are
  `/info`, `/shutdown` and `/restart`; custom colours and macro names are typed in after
  their button asks for them. Off by default; the first chat to
  write to the bot is paired, and only that one is obeyed. The terminal prompt and brains windows stay on the
  computer.

### Changed

- Lighter while nothing is on screen: once the cursor has rested for two seconds, with no
  window of the program open and neither *Highlight mouse clicks* nor *Find cursor* ticked,
  the program looks at the mouse five times a second instead of thirty. On Windows the
  monitor layout is re-read twice a second, as on macOS and Linux, not on every frame.

### Fixed

- The program's windows now show the IdleWalker logo in their title bar, on the taskbar and
  in the window switcher, in place of the system's blank icon (Windows and Linux; macOS
  takes the icon from the app bundle). On Windows, `idlewalker.exe` carries the logo too, so
  Explorer, shortcuts and Task Manager show it, with the name IdleWalker.
- Installing the Nerd Font from the terminal prompt window: Oh My Posh versions before 30
  are now run without their full-screen interface, a failed install is no longer reported
  as installed, its real error is shown instead of unreadable terminal codes, and only
  MesloLGM counts as the font rather than any Nerd Font on the machine.
- The terminal prompt window now also sets up Elvish, Xonsh and Yash, the rest of the shells
  Oh My Posh documents, and sets the font in each named VS Code profile, in Flatpak and Snap
  editors, in more VS Code based editors, in Scoop's Windows Terminal, and in Black Box.
- The terminal prompt window now also covers WSL distros, MSYS2 and Cygwin shells, Zsh and
  Fish added to Git for Windows, JetBrains IDEs, Tilda, COSMIC Terminal, iTerm2 Dynamic
  Profiles, portable VS Code and Windows Terminal, and Windows shortcuts with their own
  console font. Terminals whose font cannot be set from outside are listed with where to set it.
- The terminal prompt window has an Appearance panel for font size, colour scheme, cursor,
  opacity, ligatures and default shell, written to each terminal that has the setting and
  put back with the rest. It also covers ROXTerm, LilyTerm, Flatpak Ptyxis and Black Box, and
  lists more terminals with where to set their font.
- Walkers on macOS no longer wobble or stretch while walking: each sprite window keeps
  its size and sits on whole points, and the picture moves inside it in one transaction.
- Smoother motion on macOS: frames follow the display's refresh through a display link
  instead of a 16 ms timer, and battery mode is an exact half of the refresh rate.
- Regular hitches on macOS: the battery check no longer launches `pmset` on the UI
  thread, the windows are no longer re-raised every second, and the display layout is
  read twice a second instead of several times a frame.
- The painter on macOS no longer drops to the efficiency cores on Apple Silicon.
- Painting runs on two threads where there are cores to spare, and the paint budget no
  longer flips the frame rate back and forth when the demand hovers near it.
- On macOS with displays of different scaling, tray panels no longer open in the wrong place
  or close when clicked.
- On macOS, each brightness slider now uses the same display number as the card on that monitor.
- On macOS, the terminal prompt window can now set the Nerd Font in Terminal: the app
  bundle declares that it sends Apple events, so macOS asks once to let IdleWalker control
  Terminal instead of refusing silently. When the permission is refused, the window now says
  where to allow it.
- The terminal prompt's icons and colours now come out right in every terminal profile, not
  only the default one, following the Oh My Posh documentation for each terminal:
  - Windows Terminal: the font goes into every profile that had a font of its own (those
    overrode the default), the older `fontFace` key is replaced, and the colour adjustment
    that breaks Powerline separators is turned off.
  - VS Code: the contrast rule that recolours the prompt's segments is turned off along
    with setting the font.
  - Console windows: every program or window title with its own font under `HKCU\Console`
    is set, not only the default; those kept Consolas before.
  - macOS Terminal, GNOME Terminal and Konsole: every profile, not only the default.
  - macOS Terminal and iTerm2 now get the font's real PostScript name, `MesloLGMNFM-Regular`:
    Nerd Fonts have shortened it since version 3, and Terminal answers "done" to a name it
    does not know while keeping its old font. The name macOS itself resolves the font to
    is used first, the profiles are read back afterwards, the font's other names are tried
    in turn, and the window says which profiles still have another font if none took,
    instead of reporting the font as set. The window could not read Terminal's answer
    before, since `tab` inside a `tell application "Terminal"` is its window-tab class.
    The status line asks the running Terminal too, instead of its settings file, which
    Terminal writes only when it quits.
  - iTerm2: the font for non-ASCII text as well, where a profile has one.
  - Bash: a `.bash_profile` that hid `.bashrc` is made to load it on Windows (Git Bash) and
    Linux too, not only on macOS.
  - Nushell: the window says when Nushell is too old (0.104 is needed), and "Remove" and
    "Uninstall" delete the script `oh-my-posh init nu` leaves in Nushell's autoload folder.

### Added

- "Highlight mouse clicks" in the menu: a spot under the cursor at every click, yellow for
  the left button and blue for the right. It follows a drag, fades where the button was let
  go, is sized by each monitor's display scaling, and shows in screen captures.
- "Find cursor" in the menu: pressing Ctrl twice (or Shift or Alt, as chosen there) puts a dark halo with a bright ring around
  the cursor, on whichever monitor it is. A click, a key or three seconds' rest dismisses it.
- The colours of the cursor indicators can be chosen in the menu: the left and the right
  click's spot under "Highlight mouse clicks", and the ring under "Find cursor", each from
  a list or any colour with "Custom...".
- Rust port of the C# Windows original, running on Windows, macOS and Linux.
- Settings menu and dialogs drawn by the program.
- Automated builds and releases for all supported platforms.
- MIT license, third-party notices and contributor documentation.
- External monitor brightness on Apple Silicon Macs, through DDC/CI, including monitors that
  accept a new level but will not report their current one.
- Software dimming on macOS for external monitors that DDC/CI cannot reach.
- "Check for updates" in the settings menu, and a check in the background every few hours.
  When a new version is found, a dialog offers the download and explains that the running
  copy must exit first.
- "Terminal prompt..." in the settings menu: a window that installs or updates Oh My Posh,
  downloads its themes, puts the chosen theme into every shell found on the machine
  (PowerShell 7, Windows PowerShell, bash, zsh, fish, Command Prompt through Clink, nu),
  installs the Meslo Nerd Font, sets it as the terminal font in VS Code, Windows Terminal,
  console windows, macOS Terminal, iTerm2, GNOME Terminal and Konsole, and can take the prompt
  out of every shell again or uninstall Oh My Posh
  altogether, through the package manager that installed it. On Windows it also lets
  PowerShell load its profile when the execution policy forbids it.
- The terminal prompt window also knows Tilix, Xfce Terminal, kitty, Alacritty and Tabby,
  Windows Terminal Canary and Code - OSS, and reports WezTerm and Ghostty as needing nothing, since
  they carry the icons themselves. It then grew to cover the rest of the popular terminals:
  on Windows ConEmu and Cmder (every configuration, in `ConEmu.xml` or the registry), PuTTY
  (every saved session), and mintty as Git Bash, MSYS2, Cygwin and wsltty ship it; on Linux
  MATE Terminal (every profile), Ptyxis, GNOME Console, Guake, elementary Terminal, Terminator
  (every profile), LXTerminal, QTerminal, Deepin Terminal, Sakura, foot, PuTTY, and xterm and
  urxvt through `~/.Xresources`; and everywhere Hyper, Rio, Warp, Wave and the Zed editor's
  terminal. Every terminal setting it changes is recorded with the
  value that was there, in `terminal-undo.txt` in IdleWalker's folder; "Put the terminals
  back" restores them all, and "Uninstall" restores them and removes the font files the
  window installed, leaving a font that was already there alone. After each font task it
  writes `terminal-debug.txt` beside it: every program it ran and what that printed, for
  working out why a terminal did not take the font.

### Changed

- Linux downloads are now a single executable that runs on glibc 2.28 and later, instead of a
  tar archive that needed glibc 2.34.
- macOS downloads are now one zip holding a universal `IdleWalker.app`, instead of a tar
  archive per CPU type.
- On macOS, a click on the status bar icon now opens the brightness panel.
- The Angry Birds look and move more like birds: soft feathered shading instead of a plastic
  shine, bounding hops, quick held glances, faster breathing and an occasional fluff-and-shake.

### Removed

- Mr. Bean and the Pink Panther, along with their menu entries and the antics only they used.
  Saved memories of the other walkers are kept.
