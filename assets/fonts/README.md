# Runtime font assets

The native renderer can rasterize TrueType fonts with full Unicode glyph metrics and a WGPU alpha atlas.

No font binary is checked into this repository by default. The runtime first honors `HTAH_FONT_PATH`, then checks platform-specific locations:

- Android: prefer `/system/fonts/NotoSansVietnamese-Regular.ttf`, then Noto Sans and Roboto system faces. Every candidate is checked for the full Vietnamese alphabet, including all tone-mark forms, before it is accepted.
- Desktop: common Noto Sans, DejaVu Sans, Liberation Sans, Arial locations.
- iOS: provide an app-bundled font at `assets/fonts/HTAH-Regular.ttf` or set `HTAH_FONT_PATH` to the resolved bundle path during app initialization.

Choose a font that is licensed for redistribution in the game package. Noto Sans is one suitable family when obtained from its official distribution and included with its OFL license notice. Do not copy an arbitrary operating-system font into this folder.

When no font can be loaded, WGPU keeps the old bitmap text fallback and logs a warning. A font with missing Vietnamese glyphs is rejected rather than allowing its `.notdef` tofu boxes into the atlas; unsupported non-Vietnamese symbols use the question-mark fallback. The application must not claim Vietnamese font parity on a platform that is using the bitmap fallback.
