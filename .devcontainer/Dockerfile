FROM mcr.microsoft.com/devcontainers/base:ubuntu24.04

USER vscode
ENV PATH="/home/vscode/.cargo/bin:${PATH}"
ENV CC=clang CXX=clang++

WORKDIR /tmp/zed-build
COPY --chown=vscode:vscode rust-toolchain.toml script/linux ./
RUN curl --proto '=https' --tlsv1.2 -fsSL https://sh.rustup.rs \
        | sh -s -- -y --no-modify-path --default-toolchain none \
    && bash ./linux \
    && cargo --version \
    && sudo rm -rf /var/lib/apt/lists/*

WORKDIR /workspaces
