# Metroidvania Map Generator

A desktop tool that generates random Metroidvania style maps. Rooms are grouped by biome,
biomes are linked by corridors, and every room is reachable. You can pan, zoom, mark boss
and save rooms, place rooms by hand, tune the generation from a built-in settings panel, and
export the result.

Built with Rust and [egui](https://github.com/emilk/egui).

## Screenshots

[![1](docs/1-thumbnail.png)](docs/1.png) [![2](docs/2-thumbnail.png)](docs/2.png) [![3](docs/3-thumbnail.png)](docs/3.png)
[![4](docs/4-thumbnail.png)](docs/4.png) [![5](docs/5-thumbnail.png)](docs/5.png) [![6](docs/6-thumbnail.png)](docs/6.png)

## Features

- Random maps made of rectangular rooms on a grid, connected through doors.
- Biomes grown one after another, each linked to the map by a corridor.
- Secret rooms: 0 to 5 per biome, added as 1x1 dead ends.
- Portal rooms: 0 to 5 per biome, added as 1x1 dead ends.
- Save rooms: 0 to 5 per biome, added as 1x1 dead ends.
- Boss rooms: 0 to 5 per biome, with one entrance and one exit.
- Corridors: 0 to 5 per biome. Extra corridors join two biomes that face each other and
  create loops. Two corridors never come closer than 3 cells, diagonals included.
- Same seed and settings always give the same map.
- Boss, save, secret and portal rooms can also be set on any room with the keyboard.
  Each one replaces the previous type of the room.
- The same types can be set by dragging an icon from the palette onto a room.
  Dropping an icon on a room that already has it clears it, like the keys.
- Rooms, boss rooms and corridors can be placed by hand by dragging a size from the
  Rooms panel onto the map. They snap to the cell grid and get a door to each room
  they touch. See [Placing rooms](#placing-rooms).
- Placed rooms can be dragged with the left button to another spot. See
  [Moving rooms](#moving-rooms).
- Rooms can be repainted with a biome brush, and moved in groups.
- Several layers, each with its own rooms, color, opacity, lock and visibility.
- A label next to the cursor tells what a release or a click does.
- Faint grid behind the map, one line per cell, toggled with G.
- Palette over the map: biomes to paint with, and room types to drag onto a room.
- Room tooltip with its size in cells and in pixels.
- Status bar with the seed, the room count, the active layer, the zoom and the mode.
- Dark and light themes.
- Biomes and settings saved as JSON. Biomes can be imported from any JSON file.
- Export of the map as a zip holding a PNG image, an SVG image and a JSON description.

## Download

Prebuilt files are available on the
[releases page](https://github.com/MrKitey/metroidvania-map-generator/releases):

- Windows: `metroidvania-map-generator-<version>-windows-x86_64.exe`. The file is not
  signed, so Windows SmartScreen shows a warning on first launch.
- Linux: `metroidvania-map-generator-<version>-linux-x86_64.AppImage`. Make it executable,
  then run it:

```sh
chmod +x metroidvania-map-generator-*-linux-x86_64.AppImage
./metroidvania-map-generator-*-linux-x86_64.AppImage
```

On Linux, the file dialogs for import and export need a running `xdg-desktop-portal`.

## Requirements

To build from source:

- Rust with edition 2024 support. Install it from [rustup.rs](https://rustup.rs).
- On Linux, the system libraries required by egui/wgpu and the file dialog:

```sh
# Debian, Ubuntu
apt install pkg-config libxkbcommon-dev libwayland-dev libvulkan-dev libx11-dev libxcursor-dev libxi-dev libxrandr-dev
# Fedora
dnf install libxkbcommon-devel wayland-devel vulkan-loader-devel libX11-devel libXcursor-devel libXi-devel libXrandr-devel
# Arch
pacman -S pkg-config libxkbcommon wayland vulkan-icd-loader libx11 libxcursor libxi libxrandr
```

## Build and run

```sh
git clone https://github.com/MrKitey/metroidvania-map-generator.git
cd metroidvania-map-generator
cargo run --release
```

Run the tests with `cargo test`.

## Controls

The same list is shown in the app with the `?` button in the header.

| Input | Action |
|---|---|
| Ctrl+N | New project |
| Ctrl+O | Load a project |
| Ctrl+S | Save the project |
| Ctrl+Z | Undo |
| Mouse wheel | Zoom |
| Middle drag | Pan |
| Drag from Rooms | Place a room, see [Placing rooms](#placing-rooms) |
| Left drag on a room | Move it, or the selection, see [Moving rooms](#moving-rooms) |
| Left drag on an empty spot | Select the rooms of the active layer |
| Click a biome of the palette | Biome brush: click or drag over rooms to paint them |
| Drag a type of the palette | Set the type of a room |
| Del or Backspace | Delete the selection, or the room under the cursor |
| C | Recenter the map |
| G | Show or hide the grid |
| F | Show or hide the layer frames |
| B, S, H, P | Boss, save, secret or portal room under the cursor, press again to clear |
| L | Open the Rooms tab |
| M | Open the Biomes tab |
| Tab | Open or close Settings, or go to the next control when one has the keyboard |
| Esc | Cancel a gesture, close the shortcuts or the Tools panel, or quit |

The map and room keys are disabled while Settings is open, so typing in its fields is safe.
Quitting, loading or starting a project asks first when there are unsaved changes.

The header has three groups of buttons:

- Project: recent projects, new, load, save, and the project name. Click the name to edit it.
- Map: undo, Regenerate Map and Export. See [Export](#export).
- Display: Tools, layer frames, grid, recenter, Settings, theme and shortcuts.

## Layers

The Layers tab of the Tools panel shows one card per layer. Edits and generation only
change the active layer. Drag the grip of a card to reorder it. A locked layer refuses edits
and generation. The first layer cannot be deleted. Deleting a layer that has rooms asks first.

## Placing rooms

Press L, or open the Rooms tab of the Tools panel. It lists every allowed size in three
sections that fold: rooms, boss rooms and corridors.

- Drag a size onto the map. It snaps to the cell grid, centered on the cursor cell. Each cell
  is one screen, so the position is always a multiple of the screen size in pixels, shown next
  to the cursor.
- The room is green with a check where it fits. It is red with a dashed outline and a cross
  where it overlaps another room.
- Release on a free spot to place it. Release off the map, or on a blocked spot, cancels.
  Right click or Esc cancels during the drag.
- The room gets one door per room it touches, in the middle of the shared side, and the
  biome of the first room it touches. Without a neighbor it has no door.
- Boss sizes place a room with the boss marker, corridor sizes place a corridor.
- Placed rooms are lost when the layer is regenerated.
- The sizes are edited under each section, from 1 to 100 cells per side. "Reset" restores the
  defaults. Extra corridors between biomes need a size 1 cell thick.

## Moving rooms

Press the left button on any room and keep it down to drag it. The room keeps the
grabbed point under the cursor and snaps to the cell grid. The preview is the same as when
placing a room. Drag a selected room to move the whole selection, or the name of a layer to
move the whole layer.

- Release the button to drop it. If the spot is taken, or the cursor is off the map,
  the room stays where it was. Right click or Esc cancels the drag.
- The doors of the room are removed. It gets one door per room it touches at the new
  spot, in the middle of the shared side, and the biome of the first room it touches, so
  its color follows. Without a neighbor it keeps its biome and has no door.
- The kind and the marker of the room are kept.
- A click without leaving the cell changes nothing.
- A room moved away from the others can leave the map in several parts.
- Moves are lost when the layer is regenerated.

## Settings

Press Tab, or the gear in the header, to open the panel on the right.

- Seed: shows the current seed. Type one and press "Use seed" to rebuild that map.
- Screen size: size of one in-game screen in pixels. One cell stands for one screen.
- Rooms per biome: minimum from 1 to 50, and maximum where 0 means no limit. Secret, portal,
  boss and save rooms are not counted, nor the room behind each boss.
- Autosave: writes the open project again some seconds after the last edit. It starts once
  the project has a file.

A refused value is explained under its field, and the last valid one stays in use. Room
counts, room sizes and biome counts apply on the next generation. The panel and the status bar
remind you while some of them wait.

**Biomes tab of the Tools panel**

- One foldable entry per biome, with its name and a color picker.
- "Secret rooms", "Boss rooms", "Save rooms" and "Portal rooms" sliders: number of each in
  the biome, from 0 to 5, 1 by default. A boss room is followed by a normal room.
- "Corridors" slider: from 0 to 5, 1 by default. The first corridor links the biome to
  the map and is always built. Each other one is built from the biome to a room of another
  biome, if a free straight line exists. The first biome has no parent, so it only gets the
  others.
- A biome used by a room of any layer cannot be deleted.
- "Add" creates a biome, "Import" loads biomes from a JSON file and generates a new map.

**Special rooms tab of the Tools panel**

- One foldable entry per room type, with its label, colors, icon and icon size.
- Drop a png, jpg or svg file on the window to replace the icon of the entry opened last.

## Export

The export button opens a save dialog and writes a zip, named `map-<seed>.zip` by default:

- `map.png`: the whole map on a transparent background, with rooms, doors and icons.
  One cell is 32 pixels tall. Large maps are scaled down to fit 8192 pixels per side.
- `map.svg`: the same drawing as a vector image, also on a transparent background.
- `map.json`: the seed, the map size in cells, the settings, the biomes, and every room
  and door.

Rooms and doors in `map.json` use cell coordinates. `biome` is an index into `biomes`,
`a` and `b` are indices into `rooms`:

```json
{
  "seed": 1792399893864564562,
  "cells": 768,
  "rooms": [
    { "x": 0, "y": 0, "w": 1, "h": 3, "biome": 3, "kind": "normal", "marker": "boss" }
  ],
  "doors": [
    { "a": 0, "b": 1, "x": 1, "y": 2, "vertical": true }
  ]
}
```

`kind` is `normal`, `corridor`, `secret` or `portal`. `marker` is `boss`, `save` or `null`. A door is
on the left edge of cell (x, y) when `vertical` is true, otherwise on its top edge.

## Data files

Files are stored in `Documents/Metroidvania Map Generator/`, in the user's Documents folder.
If that folder cannot be found, the working directory is used. Missing or invalid files
fall back to the defaults.

`biomes.json`, also the format used by "Import". `corridors`, `secrets`, `portals`, `bosses` and `saves` default to 1 when missing:

```json
[
  { "name": "Castle", "color": "#465078", "corridors": 1, "secrets": 1, "portals": 1, "bosses": 1, "saves": 1 },
  { "name": "Caves", "color": "#64462D", "corridors": 3, "secrets": 2, "portals": 0, "bosses": 0, "saves": 2 }
]
```

`settings.json`. Missing keys take their default value:

```json
{
  "viewport": [640, 360],
  "min_rooms": 5,
  "max_rooms": 50,
  "room_sizes": [[1, 1], [2, 1], [1, 2], [2, 2]],
  "boss_sizes": [[2, 2], [2, 3], [3, 3]],
  "corridor_sizes": [[3, 1], [4, 1], [5, 1], [1, 3], [1, 4], [1, 5]]
}
```

## Releases

Pushing a tag such as `v0.4.0` runs `.github/workflows/release.yml`. It builds the Windows
`.exe` and the Linux AppImage, then publishes both in a GitHub release.

- The tag must match the `version` in `Cargo.toml`, otherwise the workflow fails.
- The workflow builds with `--locked`. After changing the version, run `cargo build` so
  `Cargo.lock` is updated, and commit both files together.

```sh
git tag v0.4.0
git push origin v0.4.0
```

## Project structure

```
assets/icon.png, icon.ico  App icon for the AppImage and the Windows executable
assets/icons/              Boss, save, secret and portal icons, embedded at build time
assets/ui/                 Interface icons, 16x16 pixel SVG files
assets/fonts/              Jersey 10 and Atkinson Hyperlegible, with their OFL licenses
packaging/linux/           Desktop entry for the AppImage
.github/workflows/         Release workflow
build.rs                   Embeds the icon into the Windows executable
src/main.rs                Window and egui loop
src/app/                   Frame loop (mod.rs), project session, header, status bar, Tools
                           panel, map panel, dialogs, messages and gestures
src/world/                 Map data (mod.rs), generation (generate.rs), manual edits (edit.rs)
src/render/                Frame drawing (mod.rs), map (map.rs), cursor labels (hud.rs),
                           palette (palette.rs), room picker (picker.rs), size packing (pack.rs),
                           colors and fonts (theme.rs), controls (widgets.rs), icons (ui_icons.rs)
src/layout.rs              Cell size and map margin
src/view.rs                Camera pan, zoom and fit
src/settings_panel/        Settings panel: state (mod.rs), validated fields (fields.rs), waiting
                           changes (pending.rs), special rooms tab and size lists
src/biomes.rs              Biomes tab
src/layer.rs               Map layers
src/biome.rs               Biomes and biomes.json
src/settings.rs            Generation settings and settings.json
src/storage.rs             App folder and JSON reading and writing
src/text/                  All app texts, one file per area
src/color.rs               #RRGGBB conversion
src/icons.rs               SVG icon rasterization
src/export/                Zip export (mod.rs) with map.png, map.svg and map.json
src/project/               Project file, dialogs, recent list and Linux mime type
src/platform/              Wayland file drop
```

## License

[MIT](LICENSE). The two fonts in `assets/fonts/` are under the SIL Open Font License.
