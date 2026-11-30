# Handoff: rust-glass fork ("glass kit")

Goal from the user: fork rust-glass and implement all eight suggested changes so it can serve as a reusable Liquid Glass UI toolkit for any future app. Subagents and anything in the cloud environment are allowed.

Repo: `/home/user/rust-glass`. It was cloned from https://github.com/masterkpg/rust-glass (remote `upstream`, release v0.4.0, commit 92ca11a). **The user's fork is https://github.com/tracesfx/rust-glass (remote `origin`).** `glass-kit`, the three `wip/*` branches and upstream `main` are pushed there. Push new commits with `git push origin <branch>`. **As of the 2026-11-30 run, the commits from 4c142e8 back to the rebase (everything listed below as done in that run) could not be pushed: the session's git proxy refused tracesfx/rust-glass with 403 because the repository was not in the session's sources.** They were handed to the user as a git bundle; see "Getting the unpushed work" below. Never push to `upstream`, which is the upstream author's repo.

## Environment setup (already done in this container, redo in a new one)

```bash
sudo apt-get install -y mesa-vulkan-drivers libxkbcommon-dev libwayland-dev libxkbcommon-x11-0 xvfb x11-apps imagemagick
```

- lavapipe (software Vulkan) gives working headless renders: `cargo run --release -p showcase -- --capture DIR` writes a PNG per page. Look at the PNGs with the Read tool.
- Windowed apps run under `Xvfb :99` with `DISPLAY=:99`. Take screenshots with `xwd -root -silent | convert xwd:- out.png`.
- Always build with `--release` to share the cache. A clean build takes about 2.5 minutes on 4 cores.
- CI checks (as in `.github/workflows/dev.yml`): `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, the same with `-p rust-glass --all-features` and with `--no-default-features`, `cargo clippy -p rust-glass -p web --target wasm32-unknown-unknown -- -D warnings`, `cargo test --workspace`, `cargo test -p rust-glass --all-features`, `RUSTDOCFLAGS=-D warnings cargo doc -p rust-glass --no-deps --all-features`.
- Never share one `CARGO_TARGET_DIR` between two checkouts of the workspace: the path crates get the same artifact names and tests then link the other checkout's rust-glass.
- Commit trailer:
  ```
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Ginn2qiE3kKmGjGEXEFM6h
  ```

## Getting the unpushed work

The 2026-11-30 run committed on a local `glass-kit` that was rebased onto `upstream/dev`, so the fork's `glass-kit` is behind and diverged. The user got `rust-glass-glass-kit.bundle`. To publish it from a machine with access to the fork:

```bash
git fetch rust-glass-glass-kit.bundle glass-kit:glass-kit-rebased
git push --force-with-lease origin glass-kit-rebased:glass-kit
```

## Status of the eight items

All eight are done on the local `glass-kit` (rebased on `upstream/dev` 1b612fa). Two are first steps with clear next steps.

| # | Item | State | Commit |
|---|------|-------|--------|
| 1 | Embeddable renderer (`GlassRenderer`) | Done | ae4433d (rebased 5a687ba) |
| 2 | egui and Bevy | egui: first step done (`rust-glass-egui`, glass over an egui frame). Bevy: not started; Bevy 0.20 is on wgpu 30, so it is possible | 9a9ee8a |
| 3 | Themes as data (serde, TOML), Glass Studio | Done | 330b45e |
| 4 | Design tokens (`SurfaceRole`, `Theme::material_for`) | Done | 330b45e |
| 5 | Glass in any shape | Done | ef6e942 |
| 6 | Web build (wasm32, WebGPU) | Done, `examples/web` | 4c142e8 |
| 7 | Components, re-scoped: split view, glass container, page control, badges, concentric corners | Done (upstream has toolbar and popups; the wip toolbar and popover were dropped) | 875bf56 |
| 8 | `image` feature, `persistence` feature with window state | Done | 7713f2a |

### How each was verified (2026-11-30 run)

- Rebase: all CI checks; captures of every page identical to `upstream/dev` except the timing text on the lab page.
- Themes: captures of every page identical before and after the move to surface roles; TOML round trips for the new upstream fields; Glass Studio checked by render.
- Shapes: `examples/showcase/tests/shapes.rs` renders every kind headless (fixed: it painted into an unregistered layer); disc field test fixed (one-sided gradient at the border); `--bench` within budget (+1.7 percent on lavapipe, 3 more allocations per frame).
- Components: `crates/rust-glass/tests/components.rs` (fixed: split view content margin, page control focus); renders of the new Containers & Layout page, a container split, a dragged split view, badges.
- Web: `examples/web` built with wasm-bindgen 0.2.130 and run in Playwright's headless Chromium with `--enable-unsafe-webgpu` on SwiftShader. Headless Chromium there cannot show or read a WebGPU canvas and loses its GPU connection once a canvas is presented, so the page has `?capture=N`: it draws offscreen and reads frame N back into `window.__capture`; `examples/web/capture.js` drives it. Renders and clicks (button, segmented control, tab bar) checked by eye.
- egui: `crates/rust-glass-egui/tests/glass_over_egui.rs` (GPU test, lavapipe), picture checked by eye.
- image and persistence: tests in `tests/image.rs` and `persist.rs`; window restore and save checked with the showcase under Xvfb (`--quit-after`, `RUST_GLASS_CONFIG_DIR`).
- The windowed showcase under Xvfb after the host split; the sidebar now scrolls in short windows.

## Next steps

1. Publish the bundle to the fork (above), and make sure future runs have tracesfx/rust-glass in their sources.
2. Bevy plugin (`rust-glass-bevy`): `GlassRenderer` with Bevy's `RenderDevice`/`RenderQueue`, the camera target as a texture for glass to bend. Bevy 0.20 / wgpu 30.
3. egui, step two: glass widgets inside egui's layout with egui drawing over glass (ROADMAP, "egui integration"), and an eframe example.
4. Web: the showcase itself on a page, clipboard through `navigator.clipboard`, WebGL2 fallback, a check on a real GPU.
5. `Theme::typography` in theme files and the Rust export.
6. The 3 extra allocations per frame from glass shapes (TODO.md).
7. Open items in TODO.md under "Glass Studio", "Glass in any shape" and v0.5.
