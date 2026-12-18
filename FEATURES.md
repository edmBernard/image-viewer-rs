# Features

## Layouts

Four layout modes to compare images:

- **Grid**: Arranges images in a grid. The number of columns is auto-computed from the image count, or set manually via the "Grid Width" setting. Use grid layout when comparing many images at once.
- **Stack**: Shows one image at a time, filling the entire window. Switch between images using `Shift + 1..9` or the numbered buttons in the bottom bar. Useful for pixel-perfect A/B comparison in the same screen area.
- **Horizontal**: Places images side by side from left to right.
- **Vertical**: Places images top to bottom.

Press `L` to cycle through layouts. Double-click to quickly toggle between Grid/Stack or Horizontal/Vertical.

## Zoom

- **Global zoom**: All images share the same base zoom level. Use `Ctrl/Cmd + 1..5` for preset zoom levels (1x to 16x), or `Ctrl/Cmd + Shift + 1..5` for fractional zooms (1/2 to 1/32). The zoom drag value in the bottom bar allows fine-grained adjustment.
- **Per-image zoom**: Hold `Z` and left-click on an image to zoom it in, or right-click to zoom it out. Other images adjust their pan to stay synchronized.
- **Scroll zoom**: When scroll behavior is set to "Zoom" in settings, the mouse wheel zooms in and out.
- **Fit to screen**: Click the "Fit" button to scale all images to fit within their layout cells.
- **Reset**: Click "1:1" to reset all zoom to native resolution.

## Pan

Click and drag anywhere to pan all images simultaneously. The pan is synchronized: all images move together, which is useful for comparing the same region across different images. When scroll behavior is set to "Move", the mouse wheel pans vertically and horizontally.

## Rotation

- **Global rotation**: Press `R` to rotate all images 90 degrees clockwise.
- **Per-image rotation**: Hold `E` and left-click on an image to rotate it CW, or right-click for CCW. This lets you fix orientation on a per-image basis without affecting others.

## Multi Cursor

Press `C` or toggle the checkbox in settings to enable synchronized cursors. A red crosshair appears on each image, mirroring your mouse position relative to each image's cell. This makes it easy to inspect the exact same pixel location across multiple images.

## Minimap

Press `M` or select **Enable Minimap** in Settings. When an image is too large to fit in its cell, an overview appears in the upper-right corner. A red frame tracks the visible region as you pan and zoom.

The minimap is off by default. Click **Save Settings** to remember your choice, even if you changed it with `M`. The setting is stored as `minimap_enabled` under `[misc]`.

## Split Comparison

Open two images and press `S` or click **Split** in the bottom bar. The first image appears on the left as the reference. Choose a different image from the **Ref** dropdown at any time. Split and FLIP share the same reference.

- Drag the divider to reveal more of either image. Drag elsewhere to pan both images. The divider keeps its position until you restart the viewer.
- Each side shows its filename using your **Style** settings.
- Hold Space to see the reference alone. Release it to restore the split.
- Press `S` again or Escape to exit.

With more than two images, each candidate shares a cell with the reference. Dragging one divider moves them all. In Stack layout, use the numbered buttons or `Shift + 1..9` to select any image. Selecting the reference shows it on both sides and keeps the divider in place.

## FLIP Comparison

FLIP highlights perceptual differences between a reference image and each of the other images.

1. Open at least two images with the same pixel dimensions. The first image is the default reference.
2. To change the reference, open the **Ref** dropdown in the bottom bar and choose a numbered filename. Hover over an entry to see its full path.
3. Press `F` or click **FLIP** to show the error maps. The reference keeps its original appearance. Press `F` again to return to the originals.

The reference number is underlined and colored in the bottom bar. The button background shows the image selected for Stack layout. For example, with **Ref 1** and button **2** selected, Stack shows image 2's error map against image 1 when FLIP is on.

Each map's label shows the mean FLIP error, from 0 to 1. Lower values indicate closer matches. If an image has different dimensions, its label shows both sizes and the original image stays visible.

The reference follows its image when you reorder the list. In Review Mode, it stays in the same slot as you navigate between sets.

## Add Mode

By default, dropping new images into the window replaces the current set. Toggle **Add Mode** with `A` or the "Add" button in the bottom bar. When enabled, dropped images are appended to the existing set instead of replacing it.

## Image List Panel

Click the `☰` icon in the bottom bar to open the image list on the left side. This panel shows all loaded images by filename and provides:

- **Drag-and-drop reordering**: Drag an image entry up or down to change its display position. The layout updates immediately.
- **Image removal**: Click the `✖` button next to an image to remove it from the viewer. Remaining images are re-laid out automatically.

## Save Cropped Images

Press `P` or click the `⛶` icon in the bottom bar to save each image's currently visible crop to disk. Files are saved in JPEG format next to the original, with a `_crop` suffix (e.g., `photo.png` becomes `photo_crop.jpg`). This is useful for exporting exactly the region you're viewing.

## Review Mode

Review mode is designed for navigating through sets of related images that follow a naming convention (e.g., renders with different passes, image processing results with different parameters).

**How to use:**

1. Open 2 or more images with a common naming pattern. For example: `shot_001_diffuse.jpg` and `shot_001_specular.jpg`.
2. Click the **Review** toggle in the bottom bar.
3. The app analyzes the filenames, finds the common radix (`shot_001`), and determines the varying parts (`_diffuse.jpg`, `_specular.jpg`).
4. The viewer lists only complete sets, with a matching file for every cell.
5. Use `◀` / `▶` buttons to navigate through the matching sets.
6. The regex patterns for each cell are displayed and editable. Modify them and click `📤` to reload the directory with updated patterns.
7. Click `↻` to re-analyze patterns from the currently loaded images (useful after manually loading different files).

**Drag-to-switch:** The `📥` toggle (enabled by default) lets you jump straight to a set by dragging one of its images into the window. The app reads the dropped file's name, works out which set it belongs to, and switches to that set instead of replacing the current batch. Toggle it off to return to the normal drop-to-replace behavior.

**Zoom is preserved:** When you switch sets — with the `◀` / `▶` buttons or by drag-to-switch — the current zoom and pan are carried over to the new set instead of resetting to fit-to-screen. This keeps you locked onto the same region as you flip through related images for comparison.

**Multiple directories:** The images you start from don't have to live in the same folder. Each cell remembers its own source directory, so you can review sets where the variants are split across directories (e.g. `left/shot_001.jpg` and `right/shot_001.jpg`), and navigation resolves each cell from its respective directory.

Review mode requires files to follow a consistent naming structure.

## Settings Panel

Click `⚙` to open Settings on the right. The main controls let you choose how scrolling and interpolation work, set the screen color space, toggle the multi cursor and minimap, and set the grid width. Use a grid width of `0` for automatic sizing.

Expand or collapse each section to show or hide its controls.

- **FLIP** uses the screen diagonal in inches and viewing distance in centimeters to estimate how much detail you can see. The panel shows the resulting pixels per degree. Choose Magma or Viridis for the error maps.
- **Style** controls the font size and color of filename labels. Enable **Background** and choose a background color to keep labels readable over busy images.
- **Short Cut** lets you rebind a shortcut. Click its button, then press the desired key.

Click **Save Settings** to write your preferences to `~/.image_viewer`. The multi cursor toggle applies only to the current session.

## Interface Toggle

Press `H` to hide or show the entire UI (bottom bar, settings panel, image list). Useful for a distraction-free fullscreen view.

## Drag and Drop

Drag image files from your file explorer directly into the window. Multiple files can be dropped at once. On macOS, you can also drop images onto the app icon in the Dock or use "Open With" from Finder.

## HDR Support

HDR rendering can be enabled by setting `hdr.enabled = true` in the config file. This adds an HDR component to the camera for high dynamic range image viewing.

## Image Format Support

Supports most formats from the [image-rs](https://crates.io/crates/image) crate: JPEG, PNG, BMP, TIFF, EXR, GIF, WebP, and more. Images are uploaded as GPU textures, so they must be compatible with wgpu. Supported color types include RGB8, RGBA8, L8, LA8, RGB16, RGBA16, and L16.

## Configuration File

Settings are stored in a TOML file at `~/.image_viewer`. If the file doesn't exist, built-in defaults are used. See the [default configuration](assets/default/config.toml) for all available options.
