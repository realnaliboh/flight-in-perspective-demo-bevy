# Flight in Perspective Demo

A Bevy-based visual animation that creates a perspective flight effect using animated lines.

Screenshot:

![alt text](animation_screenshot.png)

## What it does

Spawns 1,600 colored lines that rotate and move upward from the bottom of the screen, creating a tunnel-like perspective effect as if flying through space.

## Prerequisites

### Rust
- Install Rust from https://rustup.rs/

### Linux System Dependencies

**Fedora:**
```bash
sudo dnf install gcc-c++ libX11-devel alsa-lib-devel systemd-devel wayland-devel libxkbcommon-devel
```

For graphics, install one of: `vulkan-radeon`, `vulkan-intel`, or `mesa-vulkan-drivers`

**Ubuntu/Debian:**
```bash
sudo apt-get install g++ pkg-config libx11-dev libasound2-dev libudev-dev libxkbcommon-x11-0 libwayland-dev libxkbcommon-dev
```

**Arch/Manjaro:**
```bash
sudo pacman -S libx11 pkgconf alsa-lib libxcursor libxrandr libxi
```

Install one of: `vulkan-radeon`, `vulkan-intel`, or `mesa-vulkan-drivers`

## How to run

```bash
cargo run --release
```

The animation runs on unless the window is closed. Close the window to exit and stop the animation.

## To be added later

- Animation controls