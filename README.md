# Advent of Code

## Development

The Rust and Elixir toolchains come from the Nix flake, so neither needs to be installed.

```sh
nix develop
cd 2026/Rust/day-01
cargo test --lib
cargo run
```

With [direnv](https://direnv.net) and nix-direnv, run `direnv allow` once and the environment loads automatically, in the terminal and in VS Code (with the recommended extensions).

The nixpkgs version is pinned with [tack](https://github.com/manic-systems/tack) in `.tack/`, not in a `flake.lock`. Inside the dev shell:

```sh
tack look      # show whether nixpkgs has moved
tack update    # move the pin to the latest nixpkgs-unstable
tack undo      # go back to the previous pin
```

Commit the changed `.tack/pins.lock.json` after an update.

Each year is a Cargo workspace (`<year>/Rust/Cargo.toml`) that picks up every `day-*` crate. When adding a new year, also add its `Cargo.toml` to `rust-analyzer.linkedProjects` in `.vscode/settings.json`.

`cargo run` needs your puzzle input at `inputs/input.txt` in the day's folder. It is not committed.
