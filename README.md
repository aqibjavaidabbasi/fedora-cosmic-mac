# COSMIC Mac

A macOS-style COSMIC desktop for Fedora. It survives COSMIC and Fedora updates without losing features.

## Features

- **Gestures:** three-finger swipe between workspaces with a Mac-like glide. Each maximized app gets its own space, like Mission Control.
- **Top bar:** transparent Mac-style bar that recolors to match the wallpaper, laid out like macOS (with a tray for background apps such as clipboard managers): on the left a logo menu (About, System Settings, App Store, Force Quit, Sleep, Restart, Shut Down, Lock Screen, Log Out) and the focused app's name in bold (Hide, Hide Others, Quit); on the right the extras, Bluetooth, battery, Wi-Fi, a Spotlight magnifier, the Control Center (Wi-Fi, Bluetooth, Do Not Disturb, sound, brightness, power), a Mac battery item, and a Notification Center (clock, calendar, notifications).
- **Dock and look:** a Mac-style glass Dock (tight icons with hover magnification, running-app dots, a divider, then minimized windows, Downloads and Trash; it hides only on screens showing a maximized window), frosted glass theme, MacTahoe icons, WhiteSur cursor, and Apple's SF Pro font (from your own SF-Pro.dmg; Inter otherwise).
- **Launchpad:** the App Library opens full screen over the blurred wallpaper with a search pill, 7 x 5 pages of big icons with page dots (scroll or swipe to turn pages), and folders shown as glass tiles with mini icons. It opens from the Launchpad icon at the start of the Dock or Super+A.
- **Files (Nautilus):** used everywhere instead of COSMIC Files (Dock Downloads and Trash, Spotlight, the app menu, and anything that starts `cosmic-files`), and open/save dialogs come from Files too (GNOME file-chooser portal); the default file manager, with a sidebar like System Settings: colored rounded icons, grouped places, a soft selection. The style is re-added whenever COSMIC regenerates its GTK theme.
- **App Store:** the COSMIC Store is renamed App Store and looks like the Mac App Store: the same frosted sidebar as System Settings (search, colored icons, Discover, Create, Work, Develop, Learn, Play…, Installed, Updates), and a Discover page with a featured banner, editorial cards and app shelves with GET / OPEN buttons.
- **Control Center tiles:** Edit Controls > Arrange Tiles lets you drag tiles to new places and widen a tile with the 2× button (a one-slot circle becomes a full pill, a pill becomes full width, Now Playing grows to full width). The layout is saved in `~/.config/cosmic-mac/control-center.conf`; Reset Layout restores the default.
- **Top-bar popovers:** Control Center, Wi-Fi, Bluetooth, Battery, System Monitor and the menu-bar menus use the same frosted glass as the Settings sidebar. They use a glossy glass: a lighter top edge and a translucent tint over the blurred background. Tray apps listed in `~/.config/cosmic-mac/tray-popovers` (Clippy by default) open their window right under the tray icon you clicked, with keyboard focus, like a macOS menu-bar popover.
- **Window title bars:** macOS traffic lights on the left (14px, grey when the window is in the background) for GTK apps (Files, Firefox…), COSMIC's own apps (Terminal, Text Editor, Media Player) and every window whose title bar COSMIC draws (Electron, Qt, X11 apps with the system title bar). Drag the bar to move, double-click to zoom.
- **Notifications:** banners are rounded frosted cards like macOS (app icon, small app name, bold title, message, close button) with a soft drop shadow, wider than before, and bigger text and icons on 2K and 4K displays (about 1.2x at 2560 wide, 1.5x at 3840 wide).
- **Claude Desktop title bar:** the Claude app draws its own window buttons, so `claude-titlebar.sh` makes a patched copy (instant, no extra disk space; the system package is never touched) that uses the normal system title bar, plus a launcher `claude-desktop-mac` that the app's menu entry now starts. The launcher runs the app natively on Wayland instead of through Xwayland (cheaper on battery, sharp on scaled displays; COSMIC still draws the title bar); start it with `CLAUDE_USE_WAYLAND=0` to go back to Xwayland. The launcher re-creates the copy when the package updates; run `~/.local/share/cosmic-mac/claude-titlebar.sh --remove` to go back to the stock app.
- **System alerts:** Log Out, Restart and Shut Down confirmations and password prompts are small macOS-style cards: icon on top, bold centered title, capsule buttons with the default one in blue.
- **Spotlight:** Super+Space opens a centered Spotlight Search pill with Apps, Files, Shortcuts and Settings buttons; suggestions appear as you type.
- **System Settings:** a macOS-style sidebar (search on top, colored icons, grouped pages).
- **App switcher:** Alt+Tab shows a macOS Command-Tab style row of big app icons, with the selected app's name under it.
- **Extras:** overview thumbnails are centered, and there are a Mac-style system monitor and a caffeine applet.
- **Developer menu:** a code-brackets item in the top bar (filled while any server runs) with a **Developer Services** switch (all on / all off) and one switch per service: MariaDB, PostgreSQL, nginx, PHP-FPM, Supervisor and Supervisor Studio. Edit the list with **Edit Services…** (`~/.config/cosmic-mac/dev-services`, one `unit Label` per line, `--user` in front of user units). Once `power/setup-root.sh` has run, the servers no longer start at boot and the switches need no password.
- **VPN menu:** a shield in the top bar (outlined with a slash = off, half filled = connecting, filled = connected, followed by the VPN name and how long it has been up, e.g. "London · 1h 02m") that lists every NetworkManager VPN / WireGuard connection with a switch each, a spinner while connecting, the error when it fails, and one VPN at a time. Updates live from NetworkManager signals; a slow first activation is retried once. It only runs `nmcli connection up|down`, never touching the connection settings or keys.
- **Sleep:** a Sleep tile in the Control Center, Sleep in the logo menu, and **Super+Alt+S** (this replaces COSMIC's default Screen Reader shortcut; the screen reader stays in Settings > Accessibility). With `power/setup-root.sh`, closing the lid sleeps too, also with an external display connected, and while asleep the external USB ports are switched off and USB devices can't wake the laptop (`journalctl -t cosmic-mac-usb-off`).
- **Auto-quit idle apps:** on battery, an app none of whose windows was focused for an hour gets a normal close request, like clicking its close button (unsaved work still asks; nothing is killed). Chat apps, browsers, terminals, editors, media players, the COSMIC shell and apps playing sound are left alone. Settings in `~/.config/cosmic-mac/auto-quit.conf`; `cosmic-mac-autoquit --list` shows each open app's id, and `journalctl --user -u cosmic-mac-autoquit` what was closed.
- **Light on battery:** the top-bar items do no work while idle. They wait for events instead of polling (opening a menu from a shortcut, the focused app), check Wi-Fi, Bluetooth and the Developer menu on a slow timer, and redraw only when what they show changes. The system monitor samples every 2 s on power and every 5 s on battery. `power/measure.sh` samples battery draw, wakeups and CPU use.

## Install on a new computer

Requirements: Fedora (tested on Fedora 44 with COSMIC 1.8), an internet connection, and a user with `sudo`. COSMIC is installed automatically if missing.

```bash
git clone https://github.com/aqibjavaidabbasi/fedora-cosmic-mac.git
cd fedora-cosmic-mac
./install.sh
```

Then log out, choose **COSMIC** on the login screen, and log back in.

What `install.sh` does:

1. Installs COSMIC (if needed), the build tools, and the Inter font with `dnf`.
2. Downloads the MacTahoe icons and WhiteSur icons and cursors into `~/.local/share/icons`.
3. Installs the extra top-bar applets and GPU Screen Recorder (for the Control Center's Record tiles) with Flatpak.
4. Backs up your current COSMIC settings to `~/.config/cosmic.backup-<date>`.
5. Copies the toolkit to `~/.local/share/cosmic-mac` and the launchers to `~/.local/bin`.
6. Builds the patched COSMIC parts and helper apps from source. The first build takes about 25 to 40 minutes.
7. Applies the Mac settings and turns on automatic rebuilds.
8. Prints a status check.

Your wallpaper and dock apps are kept. To copy the original owner's exact desktop instead, including wallpaper, pinned apps and every setting, run `./install.sh --restore`.

Run `./check.sh` any time to see that everything is active.

Optional, for battery life (needs your password once): closing the lid sleeps (also with an external display), USB ports are off during sleep, the Developer menu starts and stops servers without a password, and the dev servers no longer start at boot. `undo-root.sh` reverses it.

```bash
sudo bash ~/.local/share/cosmic-mac/power/setup-root.sh
```

## Updating Fedora or COSMIC safely

Always update with the script instead of a plain `dnf upgrade`:

```bash
cd fedora-cosmic-mac
./update.sh
```

What `update.sh` does:

1. Saves the current setup to git and pushes it, so there is a restore point.
2. Runs `sudo dnf upgrade --refresh` and `flatpak update`.
3. Rebuilds every customization for the new COSMIC version. Your settings are not touched.
4. Saves the refreshed setup to git again.
5. Shows the status. Log out and back in afterwards.

If you update some other way (GNOME Software, a plain `dnf upgrade`), nothing breaks. The customizations rebuild on their own at the next login or within a day. Until then, the parts that need rebuilding run as stock COSMIC.

### Upgrading to a new Fedora release

```bash
./update.sh                                     # get fully up to date and backed up first
sudo dnf system-upgrade download --releasever=45
sudo dnf offline reboot
```

After the reboot, run `./update.sh` again. It sees the new Fedora release and rebuilds everything, including the Control Center and Battery apps.

## Why features are not lost on update

- **Session never breaks:** COSMIC starts the launchers in `~/.local/bin` instead of Fedora's programs. A launcher only uses the customized build when it matches the installed COSMIC version, and otherwise falls back to Fedora's own. `apply-settings.sh` keeps `~/.local/bin` first in the login PATH.
- **Automatic rebuild:** when COSMIC is updated, `rebuild.sh` downloads that exact version's source from GitHub, applies the customizations and rebuilds. It is started by the launcher at login and by a daily timer.
- **Two ways to apply each change:**
  - **Normal case:** the scripts in `patches/*.py` make small, tolerant edits that usually still fit a new version.
  - **Fallback:** if a script no longer fits, the exact diff saved in `upstream-patches/<feature>.patch` is merged onto the new version with a git 3-way merge. After each successful build, the diff is saved again for the new version, so the fallback stays current.
- **Library changes:** after a Fedora release upgrade, or if any built program lost a library, everything is rebuilt.
- **Failure handling:** if something still cannot be applied, you get a desktop notification naming the feature. That part keeps running stock COSMIC, and everything else stays customized. `./check.sh` shows which part it is, and `~/.local/share/cosmic-mac/rebuild.log` shows why.

### If a feature fails after an update

Open `~/.local/share/cosmic-mac/rebuild.log` to see which change stopped fitting. Its source is in `~/.local/share/cosmic-mac/build/<component>`, which is the upstream code at the new version. Apply the saved diff there by hand and fix the conflicts:

```bash
cd ~/.local/share/cosmic-mac/build/cosmic-comp
git apply --3way ~/.local/share/cosmic-mac/upstream-patches/compositor.patch
```

Update the matching `patches/*.py` so it fits again, then run `~/.local/share/cosmic-mac/rebuild.sh --force`, `./check.sh`, and `./sync.sh`, and commit.

## Changing the setup

- **Control Center → Edit Controls:** pick the left-most menu bar icon (or any icon name / image path), choose which system monitor values show in the bar, and open the widget settings.
- **Your own tweaks:** change anything in COSMIC Settings as usual. Updates and rebuilds never touch your settings, so your changes are kept.
- **Resetting the Mac look:** run `~/.local/share/cosmic-mac/apply-settings.sh` to apply the Mac defaults again (dock, top bar applets, glass theme, icons, shortcuts). You can edit the file first to change those defaults.
- **Swipe feel:** edit `~/.config/cosmic-mac/animation.conf`, then log out and back in.

Save any change to GitHub:

```bash
./sync.sh && git add -A && git commit -m "Describe the change" && git push
```

## Repository layout

| Path | What it is |
| --- | --- |
| `install.sh` | Sets everything up on a new computer |
| `update.sh` | Backs up, updates Fedora and COSMIC, rebuilds, backs up again |
| `check.sh` | Shows which customizations are active |
| `sync.sh` | Copies the live setup from `$HOME` into this repo |
| `MANIFEST.txt` | COSMIC package versions, Flatpak applets and theme sources |
| `snapshot/home/` | Mirrors `$HOME`. See below |

Inside `snapshot/home/`:

| Path | What it is |
| --- | --- |
| `.local/share/cosmic-mac/` | The toolkit: `rebuild.sh`, `apply-settings.sh`, `patches/`, `upstream-patches/`, `power/` (root setup for the battery savers, and a measuring script), `systemd/` (the auto-quit service), and the sources of the Control Center, Battery, Developer menu, auto-quit daemon, maximize helper and theme tool |
| `.local/bin/cosmic-*` | Launchers that pick the customized or the stock COSMIC program |
| `.config/cosmic/` | Every COSMIC setting of the original desktop, used by `--restore` |
| `.config/cosmic-mac/` | Swipe and animation tuning |
| `.config/systemd/user/` | The daily rebuild timer and the watcher that recolors the top bar and keeps the Files sidebar style |

Compiled programs, upstream source checkouts, and the large icon themes are not stored. They are rebuilt or downloaded.

## Uninstall

```bash
systemctl --user disable --now cosmic-mac-rebuild.timer cosmic-mac-panel-contrast.path cosmic-mac-autoquit.service
sudo bash ~/.local/share/cosmic-mac/power/undo-root.sh   # if you ran setup-root.sh
rm ~/.local/bin/cosmic-comp ~/.local/bin/cosmic-panel ~/.local/bin/cosmic-panel-button \
   ~/.local/bin/cosmic-workspaces ~/.local/bin/cosmic-applet-notifications \
   ~/.local/bin/cosmic-mac-* ~/.local/bin/cosmic-maximize-to-workspace \
   ~/.config/autostart/cosmic-maximize-to-workspace.desktop
```

To bring back the old settings, restore a `~/.config/cosmic.backup-<date>` folder over `~/.config/cosmic`, then log out and back in.
