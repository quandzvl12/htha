# Runtime font assets

The native renderer can rasterize TrueType fonts with full Unicode glyph metrics and a WGPU alpha atlas.

No font binary is checked into this repository by default. The runtime first honors `HTAH_FONT_PATH`, then checks platform-specific locations:

- Android: system Roboto at `/system/fonts/Roboto-Regular.ttf` (with Noto Sans as a secondary system path).
- Desktop: common Noto Sans, DejaVu Sans, Liberation Sans, Arial locations.
- iOS: provide an app-bundled font at `assets/fonts/HTAH-Regular.ttf` or set `HTAH_FONT_PATH` to the resolved bundle path during app initialization.

Choose a font that is licensed for redistribution in the game package. Noto Sans is one suitable family when obtained from its official distribution and included with its OFL license notice. Do not copy an arbitrary operating-system font into this folder.

When no font can be loaded, WGPU keeps the old bitmap text fallback and logs a warning. The application must not claim Vietnamese font parity on a platform that is using that fallback.
