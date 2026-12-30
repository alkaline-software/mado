<p align="center"><img src=".github/readme.gif" alt="A window put on the left half by a shortcut and another on the right half, then each dragged: away from its half it takes back its own size, to the top left corner it takes a quarter, and to the top edge the whole screen, with where it will go shown before it is let go." width="100%"></p>

# Mado 窓

*Every window in its place.*

[Download](https://github.com/alkaline-software/mado/releases/latest) · [Changelog](CHANGELOG.md)

Mado sizes and places your Mac's windows. Press a shortcut, or drag a window to an edge or a corner of the screen, and it takes a half, a quarter or the whole screen. Drag it away again and it takes back its own size. One press tiles every window in rows, in columns or in a grid, and Restore puts them all back. Every shortcut is yours to set, and an app you would rather leave alone goes on a list in the settings.

Mado lives in the menu bar. It asks for Accessibility, which macOS requires of any app that moves another app's windows.

## Acknowledgments

Mado is built on the work of others. Our thanks to the people behind:

- **[Rectangle](https://github.com/rxhanson/Rectangle)** by Ryan Hanson, and Spectacle by Eric Czarny before it. Mado's places, its first shortcuts and its edges of the screen are modeled on Rectangle's, written again in Rust.
- **[GPUI](https://github.com/zed-industries/gpui)** by Zed Industries, which draws every window, and **[GPUI Kit](https://github.com/longbridge/gpui-kit)** by Longbridge, the controls in it. Mado carries copies of both with changes of its own.
- **[objc2](https://github.com/madsmtm/objc2)** by Mads Marquart and Steven Sheldon, for the calls to macOS.
- **[Kubai Icons](https://icons.kubai.design)**, the icons, with ours drawn in their hand.

Where each is used, with its license, is in [the attribution](docs/attribution.md) and [the notices](crates/mado-app/assets/licenses.txt).

An Alkaline Software app, MIT licensed.
