# Notes on the original game

`Deer Hunter 2.exe`, SHA-1 `585551228a91d5a9168987a0d8ecfe3623861a3d`, PE timestamp
`0x35f9ad3e`, image base `0x400000`. Built with Visual C++ 5, MFC 4.2 linked in, with class
names (RTTI) kept. Game and engine code is at about `0x401000` to `0x471000`; MFC and the C
runtime follow. Addresses below are in this EXE.

## The startup crash

`Dh2.cfg` on the CD has a graphics block from an older build: 60 bytes starting with the text
"display". The game's reader (`CGraphicsData::Serialize`, `0x4016d0`) expects 76 bytes of
numbers.

1. Wrong bytes land in wrong settings, then the file ends too early. The loader (`0x403270`)
   says "Config file error, resetting to defaults" and calls `0x401f30`.
2. That reset leaves the display GUID (+0x10) and the flag "use the main display" (+0x24) as
   misread: `{7D0, 1, 1, 1}` and 0.
3. DirectDraw answers `DDERR_INVALIDDIRECTDRAWGUID`. The game goes on without a screen.
4. The mouse cursor setup (`0x417091`) uses a surface that was never made: access violation
   at `0x4581a9`.

A crash dump of the unmodified game confirms it: the GUID and the DirectDraw error are both in
it. Fix: `crates/dh2-ddraw/src/cfg.rs`.

## The crash when starting a hunt

`ChooseLocationScreen` (`0x410dd0`) lists `*.gmx` in the main folder. On the CD the maps are in
`Maps`; the original installer copies them up (`data1.cab`: "Application\Map Files" goes to
`<TARGETDIR>`, and so does Help). With none found, it uses an empty list: access violation at
`0x4113bf`. Fix: the installer, and `layout.rs` for a plain copy of the CD.

## Files

| File | What it is |
|---|---|
| `DH2.cat` | Catalog of screens, buttons and art (MFC archive, `SCatalogItem`) |
| `Graphics/*.bmp` | 1086 loose 8-bit pictures: menus, guns, tools, effects |
| `Resources/*.mip` | Textures: ground and trees for each state, deer, other animals |
| `Resources/*.d2m` | 3D models: truck, cabin, barn, tree stand, rocks |
| `*.gmx` | Maps: three for each of GA, MI, PA and WA, and the target range |
| `*.adf` | Animal behaviour: deer, fox, crow |
| `Sound/*.wav` | 206 sounds |
| `Hunter.cfg` | Hunters and their records |
| `Dh2.cfg` | Settings |

### Dh2.cfg

An MFC archive: strings have a length byte in front, numbers are 32-bit. Read by `0x401e90`.

| Offset | Contents |
|---|---|
| 0x00 | Title, copyright and version strings |
| 0x44 | 6 numbers |
| 0x5c | Graphics, 76 bytes: object fields +28, +2c, +30, +34, +38, +3c, +44, +40, +08, +0c, +04, +20 (1: 8-bit software renderer, 0: 16-bit), +24 (1: main display), GUID (16 bytes, +10), +48, +4c |
| 0xa8 | Sound: 4 numbers, driver name, how often places are updated (every 5050 - 50 x this ms; it isn't a volume) |
| | Keys: 3 lists of 34 DirectInput key codes, then mouse and joystick settings |
| end | Detail level of the PC, 1 to 5 |

## How the game runs

- Startup `0x402500`: checks `0x403df0`, splash `0x403b40`, graphics `0x429690`.
- Its own software 3D renderer draws 640x480 in 8-bit colour ([RENDERER.md](RENDERER.md)). There is an optional
  Direct3D path in 16-bit, which the mod doesn't support yet.
- DirectDraw comes from `CoCreateInstance` (`0x45d050`), so the mod patches that import too.
- Menus use Windows mouse messages. The hunt uses DirectInput: keyboard `0x46fc20`, mouse
  `0x46f2b0`, only while the window is in front.
- Unlike the first game, it doesn't change the Windows highlight colour.
