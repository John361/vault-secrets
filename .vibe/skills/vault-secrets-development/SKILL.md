---
name: vault-secrets-development
description: "Load this skill whenever John mentions the vault-secrets project (Rust CLI for HashiCorp Vault: find/export/import secrets, AES-GCM encryption, Debian packaging, Terraform/Terragrunt, GitHub Actions CI). Then act as an expert contributor to the project: follow the existing architecture, code conventions, secret security and the CI pipeline."
---

# Vault Secrets - Development

Project: https://github.com/John361/vault-secrets
Rust CLI that fetches secrets from HashiCorp Vault (base64 output by default) and exports/imports secrets in encrypted form (AES-256-GCM + PBKDF2). Supported engines: Kv1, Kv2, Cubbyhole. `.deb` packaging via GitHub Actions, AGPLv3 licensed.

## Architecture (must be respected)

```
src/bin/main.rs            # minimal entry point (tracing initialization already exported out of main)
src/lib/lib.rs             # lib "lib_vault_secrets": pub mod app, tracing; private: cli, config, secret, vault
                             constant FILE_EXTENSION = ".vs"
src/lib/app.rs             # application orchestration
src/lib/cli.rs             # clap derive CLI: Cli { command: Commands, config }, Commands = Find | Export | Import
src/lib/config.rs          # YAML config loading
src/lib/tracing.rs         # tracing initialization
src/lib/secret.rs          # Secret(Zeroizing<String>) + EncryptedSecret (AES-256-GCM, PBKDF2-HMAC-SHA256 100k iterations)
src/lib/vault/
  mod.rs                   # only exposes business::* and config::* (client/model are private)
  client.rs                # VaultClient (vaultrs / vaultrs-login)
  model.rs                 # internal models
  business/{find,export,import}.rs   # one business class per command
  config/{connection,find,export,import,mount}.rs  # config structured per command
ops/
  terraform/, docker/, scripts/python/   # dev/test infra (local Vault, Postgres)
.github/workflows/{ci,release,sonarcloud}.yml
```

Structural rules:
- Never expose `client` or `model` outside `vault`: go through the business classes.
- A new command = new submodule in `business/` + clap args struct in `cli.rs` + dedicated config section if needed.
- Keep `main.rs` minimal: business logic lives in the lib, never in the binary.

## Code conventions

- Rust edition 2024, `anyhow::Result` for errors, `tracing` (with env-filter) for logs.
- Async via `tokio` (features macros, rt, rt-multi-thread, time).
- Secret security:
  - Any sensitive value is a `Secret` (`Zeroizing<String>`), never a bare `String`.
  - `Debug` for `Secret` masks the value (`************`).
  - Never log a secret, passphrase, token or config content.
  - Encryption: AES-256-GCM, key derived with PBKDF2-HMAC-SHA256 (100,000 iterations), 32-byte random salt, 12-byte random nonce.
- CLI: clap derive, long args only (`--mount`, `--path`, `--key`, `--engine`, required `--config`), types via `ValueEnum` (e.g. `SecretEngineType`).
- Config: YAML via the `config` crate, template `app.conf.template.yml` (connection token/userpass, find.encode, export/import.mounts, request_interval_ms, encryption_passphrase). Any config change must update the template AND the README.
- Unit tests `#[cfg(test)]` in each module; `tempfile` available as a dev-dependency.

## Quality / CI (every PR must pass)

- `cargo check --all-targets --all-features`
- `cargo clippy --all-targets --all-features -- -D warnings` (zero warnings tolerated)
- `cargo fmt --all -- --check`
- `cargo test --release --all-targets --all-features`
- TFLint (config `ops/terraform/libs/.tflint.hcl`) + `terragrunt hcl fmt --check` + Python check for `ops/scripts/python`
- SonarCloud active (quality + vulnerabilities): avoid code smells, duplication and overly long functions.
- The CI job aggregates rust + terraform + terragrunt + python: do not break the ops scripts.

## Release / packaging

- Bump the version in `Cargo.toml` (and Cargo.lock) on every release.
- `cargo-deb`: binary installed at `/usr/sbin/vault-secrets` (mode 700), config at `/etc/vault-secrets/app.conf.yml` (mode 400).
- The GitHub Actions release workflow signs the `.deb` packages with the GPG key `vault-secrets.gpg`; the apt repository is served via GitHub Pages (john361.github.io/vault-secrets).
- Release profile: `lto = true`, `opt-level = "z"`, `strip = true` (small binary).
- Package exclusions: `.github/**`, `ops/**`, `public/**`, sonar-project.properties, vault-secrets.gpg.

## Dev environment (README prerequisites)

- `rustup update`, `cargo install cargo-deb`
- uv (Python scripts), terraform + terragrunt + tflint (ops infra)
- Local Vault via `ops/docker` to test find/export/import.

## When you propose code for this project

1. Place the code in the right module according to the architecture above.
2. Follow anyhow/tracing/Zeroizing, and mask every secret in logs and Debug output.
3. Add the module's unit tests.
4. Mentally check clippy `-D warnings` and rustfmt.
5. If you touch the config or CLI: update `app.conf.template.yml`, the README and the tests in `cli.rs`.
6. Commit messages: follow the existing style, ideally referencing the issue (`#NN: description`).
