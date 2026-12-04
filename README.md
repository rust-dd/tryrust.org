# tryrust.org

![workflow](https://github.com/rust-dd/tryrust.org/actions/workflows/rust.yml/badge.svg)

Welcome to the interactive tutorial project, [tryrust.org](https://tryrust.org), which runs directly in your browser.

![Website screenshot](docs/site.png)

> **Note:** We continuously update the number of tutorials. It is still in progress.

## Tech Stack

- **Framework:** [Topcoat](https://github.com/tokio-rs/topcoat) 0.12: server-rendered pages, shards for the terminal and exercise list, procedures that compile and run the code
- **Styling:** [Tailwind CSS](https://tailwindcss.com) v3, prebuilt into `assets/tailwind.css` (`npx tailwindcss@3 -i tailwind.css -o assets/tailwind.css` after changing classes)
- **Rust Edition:** 2024

## Running the project

```bash
cargo install topcoat-cli --locked
topcoat dev
```

The server listens on `HOST`/`PORT` (`127.0.0.1:3000` by default). Visitors' code runs with `cargo run` in a throwaway crate under `sessions/`, so `cargo` and `rustfmt` must be on the `PATH`. Builds run one at a time, each stops after 30 seconds, and sessions idle for an hour are deleted.

## Build

```bash
topcoat asset bundle --release
```

This writes `target/release/tryrust` and its asset bundle in `target/release/assets`. Deploy both together with `public/`; the `Dockerfile` does exactly that.
