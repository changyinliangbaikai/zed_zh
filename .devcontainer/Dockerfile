FROM mcr.microsoft.com/devcontainers/base:ubuntu24.04

USER vscode
ENV PATH="/home/vscode/.cargo/bin:${PATH}"

WORKDIR /tmp/zed-build
COPY --chown=vscode:vscode rust-toolchain.toml script/linux ./
RUN sudo sed -i 's|URIs: http://|URIs: https://|g' /etc/apt/sources.list.d/ubuntu.sources \
    && printf '%s\n' 'Acquire::Retries "3";' \
        | sudo tee /etc/apt/apt.conf.d/80-zed-download-retries >/dev/null \
    && curl --retry 3 --proto '=https' --tlsv1.2 -fsSLo /tmp/zed-rustup-init.sh https://sh.rustup.rs \
    && sh /tmp/zed-rustup-init.sh -y --no-modify-path --default-toolchain none \
    && rm /tmp/zed-rustup-init.sh \
    && bash ./linux \
    && cargo --version \
    && sudo rm -rf /var/lib/apt/lists/*

ENV CC=clang CXX=clang++

WORKDIR /workspaces
