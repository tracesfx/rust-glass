# Handoff: rust-glass fork ("glass kit")

Goal from the user: fork rust-glass and implement all eight suggested changes so it can serve as a reusable Liquid Glass UI toolkit for any future app. Subagents and anything in the cloud environment are allowed.

Repo: `/home/user/rust-glass`. It was cloned from https://github.com/masterkpg/rust-glass (remote `upstream`, release v0.4.0, commit 92ca11a). **The user's fork is https://github.com/tracesfx/rust-glass (remote `origin`).** `glass-kit`, the three `wip/*` branches and upstream `main` are pushed there. Push new commits with `git push origin <branch>`. Never push to `upstream`, which is the upstream author's repo.

## Environment setup (already done in this container, redo in a new one)

```bash
sudo apt-get install -y mesa-vulkan-drivers libxkbcommon-dev libwayland-dev libxkbcommon-x11-0 xvfb x11-apps imagemagick
```

- lavapipe (software Vulkan) gives working headless renders: `cargo run --release -p showcase -- --capture DIR` writes a PNG per page. Look at the PNGs with the Read tool.
- Windowed apps run under `Xvfb :99` with `DISPLAY=:99`. Take screenshots with `xwd -root -silent | convert xwd:- out.png`.
- Always build with `--release` to share the cache. A clean build takes about 2.5 minutes on 4 cores.
- CI checks: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `RUSTDOCFLAGS=-D warnings cargo doc -p rust-glass --no-deps`.
- Commit trailer:
  ```
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Ginn2qiE3kKmGjGEXEFM6h
  ```

## Status of the eight items

| # | Item | State | Where |
|---|------|-------|-------|
| 1 | Embeddable renderer | **Done**, committed (5a687ba) | `glass-kit` |
| 2 | egui and Bevy integration | Not started (depends on #1) | — |
| 3 | Themes as data (serde, TOML), Glass Studio export | WIP, stopped midway, unverified | branch `wip/themes-tokens-studio` (6a9de05) |
| 4 | Design tokens (`SurfaceRole`, `Theme::material_for`) | WIP, same branch as #3 | `wip/themes-tokens-studio` |
| 5 | Glass in any shape (ellipse, polygon, SDF masks, icon and text) | WIP, stopped midway, unverified | branch `wip/sdf-shapes` (eb074c5) |
| 6 | Web build (WebGPU, wasm32) | Not started (depends on #1) | — |
| 7 | Components (toolbar, popover, split view, glass container, badges, page control) | WIP, stopped midway, unverified | branch `wip/components` (1058497) |
| 8 | Image decoding feature, app helpers (settings and window state persistence) | Not started | — |

The WIP branches live in git worktrees under `.claude/worktrees/agent-*`. Each is one commit of uncommitted work saved when its agent was stopped. They may not compile. Review each branch, finish it and verify it, then merge it into `glass-kit`.

### What #1 added (done and verified)

- `src/embed.rs`: `GlassRenderer::new(device, queue, format)`, `run_ui(ctx, FrameInput, |ctx, info| ..)`, `run_app`, `render(ctx, target_view, w, h)`, `wants_frame`, `stats_pending`, `frame_info`, `invalidate`, `set_full_redraw`, `set_half_resolution`. `FrameInput { size, pixels_per_point, time, events }`.
- `Context::add_texture(view)`, `replace_texture`, `texture_changed`: app textures used as images, so glass bends a game or 3D scene. Implemented as `ImageSource::{Pixels, Texture}` in `context.rs`, plus `Renderer::sync` / `add_texture_at` / `add_image_at` in `gpu/mod.rs`. Image ids now come only from `Context`.
- `src/host.rs`: the window host moved out of `app.rs`, behind the default `winit` feature (winit, accesskit_winit and arboard are now optional). Public `WinitInput` (winit events to rust-glass events, plus clipboard) and `cursor_icon`.
- `Waker::new`, public `Context::set_waker`, `accessibility::from_accesskit_event`, `pub use wgpu`.
- `tests/embed.rs`: a GPU test drawing glass over an app texture, including `texture_changed`. Passes on lavapipe.
- `examples/embedded`: a winit and wgpu app with its own shader scene and a glass HUD and tab bar over it. Checked by screenshot under Xvfb.
- GUIDE section "Inside your own wgpu app", and a CHANGELOG Unreleased entry.
- Verified: clippy is clean with default features and with `--no-default-features`, the embed test passes, and the guide doc tests pass. **Not yet re-run after the final edits:** the full `cargo test --workspace`, `cargo fmt --check` and `cargo doc -D warnings`, and the before/after capture comparison. The baseline captures were in the scratchpad `cap0` folder; re-render from 92ca11a if that folder is gone.

## Important: upstream moved on

`upstream/dev` has six newer commits than v0.4.0 (as of 2026-11-30 01:05 +0100). They include a navigation bar, a large title and toolbar (measured on iOS 27 Mail), toolbar search, menus that flow out of their control as liquid drops, fonts and platform idiom in the theme, and web and phones on the roadmap. **Next step:** rebase `glass-kit` onto `upstream/dev` (`git fetch upstream dev && git rebase upstream/dev`). Then re-scope #7 to what upstream still lacks, likely the split view or sidebar, the glass container, badges and the page control. Upstream's theme changes may also conflict with #3 and #4.

## Plan for the remaining work

1. Rebase on `upstream/dev`, then re-run the full CI checks and the capture comparison.
2. Finish and merge `wip/themes-tokens-studio`: an optional `serde` feature, a `toml` feature with `Theme::from_toml/to_toml/load/save`, hex colors, `#[serde(default)]` for partial files, `SurfaceRole` plus a role override table, widgets migrated to roles with no visual change, and Glass Studio in the showcase lab (export Rust and TOML, copy, load).
3. Finish and merge `wip/sdf-shapes`: new `GlassShape` kinds (ellipse, rounded polygon, mask SDF from alpha, icon or text via zeno), fusing across kinds, no slowdown for rounded rectangles (check with `--bench`), and a shape picker in the lab.
4. Finish and merge `wip/components`, re-scoped after the rebase.
5. #6 web: a `wasm32-unknown-unknown` target, async adapter setup (no pollster on web), a canvas host built on `GlassRenderer`, a bundled font (no system fonts on web), and no arboard. Add `examples/web` and verify in headless Chromium (Playwright is pre-installed) with WebGPU enabled.
6. #2: a `rust-glass-egui` crate (the design is in ROADMAP.md, "egui integration"; check that egui_wgpu's wgpu version matches 30) and a Bevy plugin (check Bevy's wgpu version). If the versions don't match, document that and gate the crate.
7. #8: an `image` feature with `ctx.load_image(path_or_bytes)`, and app helpers that persist settings and window size and position (behind a feature, for example `persistence` with serde_json in the config directory).
8. Update the README, ROADMAP, TODO and GUIDE for everything above, then ask the user where to push.
