> **Created by Gemini Neon** — 本ポリシーは Gemini Neon により作成されました。

# Security Policy

## Scope

HankoCraft (`hankocraft-oss`) is a 100% offline desktop application that does not collect telemetry, transmit user data over the network, or connect to external APIs.

## Reporting a Vulnerability

If you discover a security issue (for example, a crash or memory issue triggered by a crafted custom `.ttf` / `.otf` font file, or a supply-chain issue in dependencies):

1. Please open a GitHub Issue or use GitHub's private vulnerability reporting feature on this repository if enabled.
2. Include reproduction steps, OS version, and the relevant input or font file details if possible.

## Binary Integrity

Prebuilt Windows binaries are currently unsigned. Users who require verified provenance can inspect the source code and build directly with `cargo build --release`.
