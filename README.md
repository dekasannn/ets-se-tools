# ETS-SE Tools

A local editor for Euro Truck Simulator 2 save files.

ETS-SE Tools is a small desktop app (Rust, egui/eframe) that lets you edit your ETS2 save
without launching the game:

- Money and driver level
- Driver skills (ADR, long distance, heavy cargo, ...)
- Garages (buy, enlarge)
- Game settings from `config.cfg`
- Unlock the whole map (cities, dealers, recruitment agencies)

It ships as a single portable binary for Windows (`ets-se-<version>-Windows.exe`) and
Linux (`ets-se-<version>-Linux`), built from the same source.

## Safety

- Keep the game closed while editing. ETS-SE Tools refuses to write if ETS2 is running.
- A backup copy of the save is created automatically before every change.
- Only your own local saves are touched; nothing is sent over the network.

## License

Personal project. All rights reserved.
