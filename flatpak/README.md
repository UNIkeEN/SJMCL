# SJMCL Flatpak

Experimental Flatpak packaging for SJMCL. This is **not** published on Flathub
yet and should be treated as a proof of concept.

## Build locally

```bash
flatpak install flathub org.gnome.Platform//51 org.gnome.Sdk//51 \
  org.freedesktop.Sdk.Extension.node24//26.08
flatpak-builder --user --install --force-clean \
  --state-dir=.flatpak-builder build-dir flatpak/club.sjmc.SJMCL.yml
flatpak run club.sjmc.SJMCL
```

To produce a single-file bundle:

```bash
flatpak-builder --force-clean --repo=repo build-dir flatpak/club.sjmc.SJMCL.yml
flatpak build-bundle repo SJMCL.flatpak club.sjmc.SJMCL
```

Local builds do not require a CurseForge API key; the manifest defaults
`SJMCL_CURSEFORGE_API_KEY` to an empty string. Export a real key before running
`flatpak-builder` if you want CurseForge integration in the built bundle.

## GitHub Actions

`.github/workflows/flatpak.yml` builds `x86_64` and `aarch64` bundles when
Flatpak files, application source, or frontend dependencies change, and uploads
them as workflow artifacts. It can also be triggered manually with
`workflow_dispatch`. The `aarch64` artifact is an experimental cross-build while
official Linux support remains `x86_64`. Pull request builds never receive
repository secrets.

## Known limitations

- The build currently requires network access (`--share=network` in
  `build-options.build-args`) because dependencies are not vendored. Flathub
  does not allow network access during builds, so a future submission needs
  `cargo vendor` and an offline pnpm store.
- In-app self-updating is not supported on Linux; updates are meant to be
  delivered by Flatpak once the app is published.
- Java runtimes downloaded by the launcher live inside the sandbox and can be
  executed there. Host Java installations under `/usr/lib/jvm` are exposed
  read-only through `--filesystem=host-os:ro` (Flatpak mounts the host OS at
  `/run/host`) and are discovered automatically by the launcher. Note that
  `/usr` is reserved by Flatpak, so `/usr/lib/jvm` cannot be exposed with a
  direct `--filesystem` entry. Other host paths can still be picked through the
  file chooser.
- `--filesystem=home` is granted because game directories can be anywhere in
  the user's home. This can be narrowed later through the document portal.
  The `.mrpack` file association is provided through the shared
  `application/zip` MIME type, matching Tauri's desktop association.
- Because the launcher grants home and removable-media access, Java processes
  launched from the app (including third-party mods) inherit that access. Only
  run mods you trust until narrower per-directory portal grants are available.

## Rendering / performance notes

The manifest sets `WEBKIT_DISABLE_DMABUF_RENDERER=1` in `finish-args` to avoid
WebKitGTK DMA-BUF rendering problems on some drivers (notably Wayland with
NVIDIA). Disabling the zero-copy path can cost some rendering performance, so it
is kept as the conservative default and should be re-evaluated on the target
hardware before changing.

To compare on a local install:

```bash
# Keep the default (DMA-BUF renderer disabled).
flatpak run club.sjmc.SJMCL

# Enable WebKitGTK's DMA-BUF renderer for one run.
flatpak run --env=WEBKIT_DISABLE_DMABUF_RENDERER=0 club.sjmc.SJMCL

# Persist the override for the current user.
flatpak override --user --env=WEBKIT_DISABLE_DMABUF_RENDERER=0 club.sjmc.SJMCL
```

Measure the WebKit web process while scrolling instance, mod and screenshot
lists:

```bash
ps -eo pid,ppid,pcpu,rss,comm | grep -i webkit
pidstat -p <WebKitWebProcess pid> 1
```

Keep the workaround unless the target hardware shows a clear CPU or frame-time
win without visual artifacts, and document any driver-specific decision here.
