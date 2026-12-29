# Pulse

A rolling CPU and memory trace for a narrow terminal.

## Try it

Install stable Rust and run from the repository root.

```sh
cargo run --release -- live
cargo run -- once
```

Samples system totals at one-second intervals. The 40-column trace keeps bounded history and skips process enumeration. Use Ctrl+C to stop live mode.

## Development

Run `cargo test` for regression checks and `cargo run -- --help` for this guide. MIT licensed.
Use cargo run -- json for a single machine-readable sample with CPU percent and memory bytes.

## Community

[Join the Discord](https://discord.gg/yzRuSd8bgT) for setup help, troubleshooting and ideas. Mention **Pulse** in **#app-support**. Use GitHub Issues for reproducible bugs and report security concerns privately.
