#!/usr/bin/env sh
# System libraries eframe (winit/glow) needs to build on Debian/Ubuntu.
set -e
sudo apt-get update
sudo apt-get install -y --no-install-recommends pkg-config libwayland-dev libxkbcommon-dev \
  libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libgl1-mesa-dev
