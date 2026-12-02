> [!IMPORTANT]
> Remove this line to confirm you've reviewed this PR before submitting.

# Zed

[![Zed](https://img.shields.io/endpoint?url=https://raw.githubusercontent.com/zed-industries/zed/main/assets/badge/v0.json)](https://zed.dev)
[![CI](https://github.com/zed-industries/zed/actions/workflows/run_tests.yml/badge.svg)](https://github.com/zed-industries/zed/actions/workflows/run_tests.yml)

Welcome to Zed, a high-performance, multiplayer code editor from the creators of [Atom](https://github.com/atom/atom) and [Tree-sitter](https://github.com/tree-sitter/tree-sitter).

此分支默认构建纯本地编辑器，支持文件编辑、语法高亮、语言服务器补全、Git、终端及语言和主题扩展。
默认构建移除了内置 AI、MCP、Zed 账号与协作功能，以及 SSH、WSL 和开发容器等远程开发入口。

macOS 可运行 `./script/bundle-mac -u aarch64-apple-darwin` 构建此版本。
上游功能的编译配置可通过 `cargo check -p zed --features full` 启用，方便维护时对照上游。

### 界面语言

此分支默认使用简体中文。可以在设置的「通用」页通过「界面语言」切换到 English，
也可在用户设置文件中将 `ui_language` 设为 `"en"`。菜单会随设置更新，
已打开的部分面板可能需要重新打开。设置键名和快捷键命令标识沿用上游格式。

本地化实现和译文基于 [ReachForStar/zed-ZH_CN](https://github.com/ReachForStar/zed-ZH_CN)。
两种语言的词条位于 `crates/zed_i18n/locales`。

---

### Installation

On macOS, Linux, and Windows you can [download Zed directly](https://zed.dev/download) or install Zed via your local package manager ([macOS](https://zed.dev/docs/installation#macos)/[Linux](https://zed.dev/docs/linux#installing-via-a-package-manager)/[Windows](https://zed.dev/docs/windows#package-managers)).

Other platforms are not yet available:

- Web ([tracking discussion](https://github.com/zed-industries/zed/discussions/26195))

### Developing Zed

- For cloud development, open the branch in GitHub Codespaces or a Dev Containers host.
  The container uses Ubuntu 24.04, installs `script/linux` dependencies, and reads
  the pinned Rust toolchain from `rust-toolchain.toml`.
- Run `cargo check --locked -p zed --bin zed` to check the desktop target.
  For a Linux GUI smoke test, run `cargo run --locked -p zed --bin zed` on a
  Linux desktop with Vulkan and a Wayland or X11 session.
- [Building Zed for macOS](./docs/src/development/macos.md)
- [Building Zed for Linux](./docs/src/development/linux.md)
- [Building Zed for Windows](./docs/src/development/windows.md)

### Contributing

See [CONTRIBUTING.md](./CONTRIBUTING.md) for ways you can contribute to Zed.

Also... we're hiring! Check out our [jobs](https://zed.dev/jobs) page for open roles.

### Licensing

Zed source code is licensed primarily under GPL-3.0-or-later, with Apache-2.0 components where marked.

License information for third party dependencies must be correctly provided for CI to pass.

We use [`cargo-about`](https://github.com/EmbarkStudios/cargo-about) to automatically comply with open source licenses. If CI is failing, check the following:

- Is it showing a `no license specified` error for a crate you've created? If so, add `publish = false` under `[package]` in your crate's Cargo.toml.
- Is the error `failed to satisfy license requirements` for a dependency? If so, first determine what license the project has and whether this system is sufficient to comply with this license's requirements. If you're unsure, ask a lawyer. Once you've verified that this system is acceptable add the license's SPDX identifier to the `accepted` array in `script/licenses/zed-licenses.toml`.
- Is `cargo-about` unable to find the license for a dependency? If so, add a clarification field at the end of `script/licenses/zed-licenses.toml`, as specified in the [cargo-about book](https://embarkstudios.github.io/cargo-about/cli/generate/config.html#crate-configuration).

## Sponsorship

Zed is developed by **Zed Industries, Inc.**, a for-profit company.

If you’d like to financially support the project, you can do so via GitHub Sponsors.
Sponsorships go directly to Zed Industries and are used as general company revenue.
There are no perks or entitlements associated with sponsorship.
