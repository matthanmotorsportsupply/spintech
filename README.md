# SpinTech

Engine build calculator from Matthan Motorsport Supply. Enter the block, cam, intake and valve specs and the power curve updates as you type.

## Download

Grab the latest build from [Releases](https://github.com/matthanmotorsportsupply/spintech/releases).

| Platform | File |
| --- | --- |
| Windows 10/11 | `spintech-windows-x64.zip` |
| macOS 11+ (Intel and Apple silicon) | `spintech-macos-universal.zip` |
| Linux x64 | `spintech-linux-x64.tar.gz` |

The macOS build isn't notarized. The first time, right-click SpinTech.app and choose Open.

## Pages

**Engine.** Bore, stroke, gasket, deck stack, chamber and piston volume. Gives displacement, compression ratio and deck height, plus suggested values solved back from a target displacement and compression. Click a suggested value to use it. Every length and volume has its own unit and a conversion column.

**Dyno.** RPM sweep of port velocity, Mach index, choke factor, VE, trapped air and fuel mass, IMEP, FMEP, BMEP, torque and horsepower. Pulse tuning (Helmholtz and 2nd to 4th harmonics) feeds the VE curve.

**Cam.** 72-point lift table (every 5° of cam rotation) with monotone cubic interpolation, rocker ratio, advance, an RPM-based VVT map, advertised duration at 0.006 in, duration at 0.050 in, centerline and LSA. Paste a full profile in one go.

**Intake.** Runner stations as rounded rectangles (or an override CSA), giving hydraulic diameter, velocity and Mach at each station, plus taper, choke point and a flow bench sheet comparing calculated, theoretical and tested CFM.

**Valves.** Intake and exhaust valve geometry with a volume build-up, mass by material, retainer and locks, and Fusion 360 parameter export. Seat geometry for both sides.

**Gas Speed.** Mean gas speed and Mach through the valve venturi.

## Colors

| Color | Meaning |
| --- | --- |
| Cyan | Input |
| Red | Unit setting |
| Magenta | What the value is |
| Yellow | Conversion, not editable |
| Green | Output |
| Orange | Suggested from the other inputs |

## Files

Builds save as `.spin` (JSON). The last build reopens on launch.

Ctrl+S save, Ctrl+Shift+S save as, Ctrl+O open, Ctrl+1 to Ctrl+6 switch pages.

## Building

```
cargo run --release
cargo test
```

Linux needs `libxkbcommon-dev libgl1-mesa-dev libwayland-dev` and the X11 dev headers.

Fonts are Inter and JetBrains Mono, both under the SIL Open Font License (see `assets/fonts`).
