GeoGebraX for Linux x86_64

Portable archive: extract the archive, then run ./geogebrax-desktop.
Debian package: install with sudo apt install ./geogebrax-VERSION-linux-x86_64.deb.

An X11 or XWayland DISPLAY and a Vulkan-capable graphics driver are required.
On Ubuntu, install the runtime libraries with:
sudo apt install libxcb1 libxcb-xkb1 libxkbcommon0 libxkbcommon-x11-0 libvulkan1 libfontconfig1

The binary is dynamically linked; it is not a static or AppImage build.
The desktop entry uses the system applications-education icon because
GeoGebraX has no distributable icon yet.
