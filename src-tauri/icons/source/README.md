# App icon sources

The app icon is the Bible Nav logo (`src/lib/components/app/app-logo.svelte`)
in the Night theme, on a square of the Night page colour (`#1a1b26`), with
the B in the Night primary green (`#9ece6a`):

- `app-icon.svg`: the ornate logo, flourishes in `#2f345e`, for 64px and up.
- `app-icon-small.svg`: the plain B, for 16 to 48px, where the flourishes
  would only blur.

Both use the logo's paths unchanged. To regenerate every size (from this
folder's parent, `src-tauri/icons`), with Inkscape and ImageMagick:

```
npx tauri icon source/app-icon.svg -o /tmp/bible-nav-icons
cp /tmp/bible-nav-icons/*.png /tmp/bible-nav-icons/icon.icns .   # desktop sizes, not android/ios
for s in 16 24 30 32 44 48; do inkscape source/app-icon-small.svg -w $s -h $s -o /tmp/bible-nav-icons/s$s.png; done
for s in 64 128 256; do inkscape source/app-icon.svg -w $s -h $s -o /tmp/bible-nav-icons/l$s.png; done
cp /tmp/bible-nav-icons/s32.png 32x32.png
cp /tmp/bible-nav-icons/s30.png Square30x30Logo.png
cp /tmp/bible-nav-icons/s44.png Square44x44Logo.png
magick /tmp/bible-nav-icons/s{16,24,32,48}.png /tmp/bible-nav-icons/l{64,128,256}.png icon.ico
```

On GNOME (Wayland) the dock takes the icon from the installed desktop
entry, so install the `.rpm` or `.deb` to see it; a bare binary shows a
generic icon.
