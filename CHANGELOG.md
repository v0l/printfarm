# Changelog

All notable changes to printfarm are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and versions follow
[Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.2.4] - 2026-12-30

### Fixed
- printfarm starts again on a clean Arch install: the AUR package now depends on the window libraries it loads at run time.

### Added
- Linux packages: a `.deb` and an AUR package, built from every release, with a desktop entry and icons.
- Marlin printers on a USB serial adapter work on Linux without root or an extra group: the packages install a udev rule, and the `.tar.gz` carries it for you to copy.
- printfarm now keeps a rotating log of startup, errors and what each printer is doing.
- `printfarm log` prints the end of the log, shows where it is (`--path`) and sets how much is logged (`--level`).

## [0.2.3] - 2026-11-25

### Changed
- The notification at the bottom of the window is now a toast with a fixed width range, and its dismiss button no longer wraps.
- Every release now includes a source archive with its checksum.

## [0.2.2] - 2026-11-01

### Fixed
- Copy and paste work again and links open in the browser, which the egui 0.37 bump had broken.

## [0.2.1] - 2026-10-31

### Changed
- egui and eframe 0.37, which keeps the window running on Wayland when its workspace is hidden.

## [0.2.0] - 2026-10-18

### Changed
- Printers are one row each: state, job, progress, time left and the control that fits. "details"
  expands a printer to its full card and "hide" folds it back. A count by state sits above the list.
- A job is copied to the printer's SD card and printed from there, so the printer carries on when
  printfarm closes. On opening, printfarm asks the printer whether its job is still running,
  finished while it was away, or whether it is printing something else.
- Hotend and bed temperatures share one line, and the camera sits beside the card when there is
  room.
- Temperatures are drawn over their sparklines, with the text kept above the line.

### Added
- Queued jobs show a picture of the part. G-code without a slicer thumbnail is drawn from its
  moves when it is added, in the background, and kept in `thumbs/` so it is drawn only once.
- A 3D preview of the print, built from the G-code moves as rounded plastic beads and drawn with
  egui_bench's `viewer3d`: turn it, zoom, scrub through the layers. Opened on a running print it
  follows the printer, drawing what is printed and the bead being printed now in orange. printfarm
  now renders with wgpu instead of glow.
- Every printer has a short id (`P01`) shown on its row and card, in the queue, notices and
  history. It is filled in for existing printers and can be edited.
- `printfarm demo` opens a window of simulated printers in different states, including faults, to
  work on the interface without hardware.
- On Linux, a mounted USB stick or SD card shows a bar with "copy queue" and "eject". Copying lets
  you pick which jobs go, checks the free space, writes 8.3 names the printer can open, skips files
  already on the card and never overwrites a different file. The jobs stay queued, marked on card,
  and the printer starts them from its card with `M23` and `M24` over serial instead of being sent
  the file again. printfarm reads the printer's card with `M20` and uses a file already there when
  its size matches a queued job, whoever put it there. Eject syncs and unmounts, then says when the card can be pulled out.
- A file manager from the printer card's "files" button: the printer's own SD card (list, print,
  delete) beside the mounted USB stick or SD card (browse folders, queue, delete).
- A printer has a loaded filament, set from a chip on its card. Jobs carry the `filament_type` from
  their G-code, a printer only takes jobs that match, and jobs held back for another filament are
  flagged "wrong filament" in the queue. A printer with no filament set takes anything, as does a
  job with none. Jobs queued before this are filled in on opening.
- Probe the bed from the card, optionally heated first, and see the mesh as a map with its range,
  leveling on or off, fade height and when it was probed. Leveling can be turned on and off and
  the mesh saved to the printer.

### Fixed
- On reopening, the progress of a print already running shows in about 4 s instead of 14 s.
- The preview no longer zigzags across infill lines or cuts across gyroid waves in big files, and
  leaves out the purge line printed before the first layer.
- Heaters are restored after probing.
- The heating label no longer flickers.

## [0.1.0] - 2026-10-16

First release.

### Added
- A card per printer with its state, temperatures and their recent trace,
  progress, layer, time left and camera.
- Marlin over USB: line numbers, checksums and resends, temperature
  auto-report where the firmware has it, pause, resume and cancel, and speed
  detection.
- A job queue, each job for one printer or any, with PrusaSlicer's estimate,
  filament, layers and thumbnail.
- A history of every print, kept when printfarm is closed, with totals.
- A console per printer.
- Snapshot and MJPEG cameras.
- A simulated Marlin printer for trying it without hardware.
