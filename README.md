# E-YOOSO X-11 Control

Cross-platform native configuration utility (GUI + CLI) written in Rust for the **E-YOOSO X-11** dual-mode gaming mouse (Wired `25a7:fab1` & 2.4GHz Wireless `25a7:fa07`, Compx CX52850P MCU + PixArt PAW3104 sensor).

## Features
- **DPI Stages (200 – 8000 DPI)** with per-stage RGB indicator color.
- **RGB Lighting Effects** (Off, Steady, Breathing, Neon, Rainbow), brightness & speed.
- **9-Button Remapping** including mouse clicks, multimedia keys, Fire button, and keyboard shortcuts (`Ctrl+C`, `Ctrl+V`, `Alt+Tab`, `F1–F12`, etc.).
- **Polling Rate** (`125 / 250 / 500 / 1000 Hz`) and live battery level readout.
- **Interactive 2D Mouse View** with clickable buttons and live RGB preview.
- **Headless CLI Mode** (`--profile`, `--dpi`, `--rate`, `--light`, `--export`) for startup scripts and hotkeys.
- **Bilingual UI**: English & Russian (`EN / RU`).

## Linux Setup (udev rules)
To run without `sudo`, install the included udev rule:
```bash
sudo cp 99-eyooso-x11.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules && sudo udevadm trigger
```

## CLI Usage
```bash
eyooso-control --dpi 1600 --rate 1000
eyooso-control --export my_profile.json
eyooso-control --profile my_profile.json
```

## Building from Source
```bash
cargo build --release
```
