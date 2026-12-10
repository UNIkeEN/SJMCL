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

## GitHub Actions

`.github/workflows/flatpak.yml` builds `x86_64` and `aarch64` bundles on every
push/PR that touches `flatpak/`, and uploads them as workflow artifacts. It can
also be triggered manually with `workflow_dispatch`.

## Known limitations

- The build currently requires network access (`--share=network` in
  `build-options.build-args`) because dependencies are not vendored. Flathub
  does not allow network access during builds, so a future submission needs
  `cargo vendor` and an offline pnpm store.
- In-app self-updating is not supported on Linux; updates are meant to be
  delivered by Flatpak once the app is published.
- Java runtimes downloaded by the launcher live inside the sandbox and can be
  executed there. Java installed on the host is not visible to the sandbox;
  users can still point the launcher at a JRE through the file chooser.
- `--filesystem=home` is granted because game directories can be anywhere in
  the user's home. This can be narrowed later through the document portal.
