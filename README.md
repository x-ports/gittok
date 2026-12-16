# gittok

Per-organization and per-repository Git credentials for GitHub, provided by a
**fail-closed** git credential helper. Each machine keeps its own tokens
(fine-grained PATs) and `gittok` hands git exactly the matching token, or none
at all.

## What it solves

- Several tokens per organization on the same machine (from the same GitHub
  account or different ones), each with its own name and optional repository
  patterns.
- Per-machine control: only the tokens you install on that machine exist there;
  every other org gets no credentials.
- Deterministic selection: the most specific rule wins (exact `repo` > glob >
  all repositories). Ties are refused instead of guessed.
- Secrets kept out of repositories and config: OS keyring by default, or an
  age-encrypted file as fallback.
- One-step git integration (`gittok setup-git`) and diagnostics (`doctor`).

## Installation

```sh
# from a clone of this repository
cargo install --path .

# or directly from GitHub
cargo install --git https://github.com/x-ports/gittok
```

It also works through a symlink named `git-credential-gittok` (git invokes it
directly when it is on `PATH`), but `setup-git` configures the absolute path of
the binary, so that is not required.

## Quick start

```sh
gittok init --machine laptop
gittok token add acme --expires 2027-03-16   # hidden prompt, or read from stdin
gittok setup-git
gittok doctor
```

`token add` prompts for the token without echoing it; when stdin is not a
terminal (pipe, CI), it reads it from stdin:

```sh
printf '%s' "$GITHUB_PAT_ACME" | gittok token add acme --expires 2027-03-16
```

## Multiple tokens for the same organization

The default token name is the org name (`acme`). To add more tokens to the same
org use `--name` and, to scope by repository, `--repo` (repeatable, supports
`*`):

```sh
gittok token add acme --name acme-infra --repo 'infra-*' --repo 'deploy-*' --expires 2027-03-16
gittok token add acme --name acme-deploy-prod --repo deploy-prod --expires 2027-03-16
gittok token list
```

Resulting routing example:

| URL requested by git            | Token used         | Reason                    |
|---------------------------------|--------------------|---------------------------|
| `github.com/acme/deploy-prod`   | `acme-deploy-prod` | exact repository name     |
| `github.com/acme/infra-db`      | `acme-infra`       | glob `infra-*`            |
| `github.com/acme/app`           | `acme`             | matches all repos         |
| `github.com/acme/infra-db` when `acme-infra` is disabled or expired | none | no fallback to the generic token |
| `github.com/acme/infra-db` with two `infra-*` tokens | none | ambiguous: fail-closed |

Tokens may be created by the same GitHub account: git receives the token as
`password` and `x-access-token` as `username`; the token itself identifies the
account and permissions. See [docs/en/routing.md](docs/en/routing.md) for
details.

## Commands

| Command | Description |
|---|---|
| `gittok init [--machine NAME]` | Create `config.toml` for this machine. |
| `gittok token add <org> [--name N] [--host H] [--username U] [--repo PATTERN]... [--expires YYYY-MM-DD] [--note TEXT] [--backend auto\|keyring\|file] [--force] [--token-stdin]` | Add a token; with `--force` rotate the existing token with that name. Without `--repo`, it applies to all repos in the org. |
| `gittok token list [--json]` | List metadata (never secrets). `--json` for scripts. |
| `gittok token remove <org> [--name N] [--host H]` | Delete the token and its secret. |
| `gittok allow <org> [--name N]` / `gittok deny <org> [--name N]` | Enable or disable a token on this machine without deleting its secret. |
| `gittok setup-git` | Configure global git: fail-closed `gittok` helper and `useHttpPath` for managed hosts. |
| `gittok doctor` | Check config, secrets, rule conflicts, expiry and git configuration. |
| `gittok git-credential get\|store\|erase` | Internal protocol invoked by git. `store`/`erase` are no-ops. |

When an org has several tokens, `allow`, `deny` and `token remove` require
`--name`; with a single token, `--name` is optional. Remotes must use HTTPS
(`https://github.com/org/repo.git`); SSH remotes bypass the helper.

To make `git push` work automatically, running `gittok setup-git` once is
enough: git calls the helper, the helper returns the right token, and if the
org/repo is unconfigured, disabled, expired or ambiguous, git authentication
fails (there are no other helpers to rescue it). In non-interactive
environments, also set `GIT_TERMINAL_PROMPT=0`.

## Where data lives

- Config: `~/.config/gittok/config.toml` (Linux; `ProjectDirs` on macOS/Windows).
- Secret (default): OS keyring, service `gittok`, account `host/org/name`.
- Secret (`file` backend): `~/.local/share/gittok/secrets/<key>.age` encrypted
  with age (hybrid post-quantum identity in `~/.local/share/gittok/identity.txt`).
- Backup of git helpers replaced by `setup-git`:
  `~/.config/gittok/git-helper-backup.txt`.
- Permissions: directories `0700`, files `0600`.

## Documentation

English (`docs/en/`):

- [Cheatsheet](docs/en/cheatsheet.md): every command and option with its purpose, plus quick recipes.
- [Architecture](docs/en/architecture.md): layers, folders, helper flow, atomic writes and config schema.
- [Routing](docs/en/routing.md): token selection rules, patterns, precedence and conflicts.
- [Security](docs/en/security.md): threat model, controls, rotation and known limitations.

Español (`docs/es/`):

- [Cheatsheet](docs/es/cheatsheet.md): todos los comandos y opciones con su propósito y recetas rápidas.
- [Arquitectura](docs/es/architecture.md): capas, carpetas, flujo del helper, escrituras atómicas y esquema de config.
- [Enrutado](docs/es/routing.md): reglas de selección de token, patrones, precedencia y conflictos.
- [Seguridad](docs/es/security.md): modelo de amenaza, controles, rotación y limitaciones conocidas.

## Development

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```
