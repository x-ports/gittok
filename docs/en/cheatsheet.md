# gittok cheatsheet

Quick reference for every command and option. Full details in
[architecture.md](architecture.md), [routing.md](routing.md) and
[security.md](security.md).

## Key concepts

- Every token has a **name** that is unique per machine; if you omit `--name`,
  the name is the organization name (`--name` is normalized to lowercase).
- You can have **several tokens for the same org** on the same machine (created
  by the same GitHub account or another): each with its own name and optional
  `--repo` patterns.
- Without `--repo`, the token applies to **all** repos in the org. With
  `--repo`, only to matching ones (`*` is the only wildcard; e.g. `infra-*`,
  `deploy-prod`).
- The helper returns the **most specific** matching token: exact repo name >
  glob with more literal characters > all repos. If there is a tie (ambiguous),
  the selected token is disabled/expired/missing its secret, or the org/repo is
  not configured, **it returns no credentials and does not fall back to a broader
  token** (fail-closed).
- Use HTTPS remotes only (`https://github.com/org/repo.git`). SSH remotes bypass
  the helper.
- Default `username` is `x-access-token`; GitHub identifies the account from the
  token, not from that username.

## Getting started

```sh
gittok init --machine laptop
gittok token add acme --expires 2027-03-16
gittok setup-git
gittok doctor
```

| Command | What it is for |
|---|---|
| `gittok --help` / `gittok -h` | General help and list of subcommands. |
| `gittok --version` / `-V` | Print the version. |
| `gittok <command> --help` | Detailed help for a subcommand. |
| `gittok init [--machine NAME]` | Create `~/.config/gittok/config.toml` for this machine. Without `--machine`, uses the hostname. If it already exists, prints it and exits without changes. |
| `gittok token add <org> [options]` | Store a new token or rotate an existing one (`--force`). Prints name, org, repos, backend and expiry; never the token. |
| `gittok token list [--json]` | List this machine's tokens (name, host, org, repos, username, backend, state, expiry, note). `--json` for scripts; never includes secrets. |
| `gittok token remove <org> [--name N] [--host H]` | Delete the token and its secret from the backend. Requires `--name` when the org has several tokens. |
| `gittok allow <org> [--name N] [--host H]` | Re-enable a disabled token without re-entering it. |
| `gittok deny <org> [--name N] [--host H]` | Disable a token on this machine without deleting its secret (reversible with `allow`). |
| `gittok setup-git` | Configure global git: removes previous helpers (global and URL-scoped for managed hosts), installs empty reset + gittok helper, enables `useHttpPath`, and backs up what it replaced. |
| `gittok doctor` | Check config, secrets, expiry, pattern conflicts and git integration. Exits `1` on any `[fail]`. |
| `gittok git-credential get\|store\|erase` | Git credential protocol entrypoint (invoked by the configured helper). `store` and `erase` are no-ops. |

## `gittok token add` options

```sh
gittok token add <ORG>
  [--host HOST]                 # defaults to github.com (GHES: your host)
  [--name NAME]                 # defaults to lowercase <org>; unique per machine
  [--username USERNAME]         # defaults to x-access-token
  [--repo PATTERN]...           # repeatable; omit to allow all repos in the org
  [--expires YYYY-MM-DD]        # gittok refuses the token from the next day on (UTC)
  [--note TEXT]                 # free-form note for 'token list'
  [--backend auto|keyring|file] # defaults to auto: OS keyring, else encrypted file
  [--force]                     # rotate the existing token with that name
  [--token-stdin]               # force reading from stdin even on an interactive TTY
```

| Option | What it is for |
|---|---|
| `--host HOST` | GitHub host (github.com or your GHES). Normalized to lowercase without `:443`. |
| `--name NAME` | Token identifier on this machine. Enables multiple tokens per org (`acme`, `acme-infra`, `acme-ci`...). |
| `--username USERNAME` | `username=` sent to git. |
| `--repo PATTERN` | Repository pattern within the org (`repo`, `repo-*`, `*`); repeatable. No `**`, `?`, `/` or uppercase. |
| `--expires YYYY-MM-DD` | Declared local expiry; after that date the helper refuses the token and `doctor` flags it. Must not be in the past when adding. |
| `--note TEXT` | Informational text (no control characters). |
| `--backend auto\|keyring\|file` | Where to store the secret. `auto` prefers the keyring and warns when it falls back to `file`. |
| `--force` | Rotate the token with that name: replaces secret, patterns, expiry and note; keeps `enabled`. If `--repo`/`--expires`/`--note` are not repeated, they become empty. |
| `--token-stdin` | Force reading the token from stdin (useful if stdin is a TTY or in scripts). |

The token is **never an argument**: if stdin is not a terminal (pipe) it is read
from stdin; on an interactive terminal it is prompted with hidden input
(`rpassword`).

```sh
# interactive (hidden input)
gittok token add acme --expires 2027-03-16

# pipe / CI
printf '%s' "$GITHUB_PAT" | gittok token add acme --expires 2027-03-16
```

## Multiple tokens for the same organization

```sh
# catch-all token for every repo (name = "acme")
gittok token add acme --expires 2027-03-16

# named, repo-scoped tokens
gittok token add acme --name acme-infra --repo 'infra-*' --repo 'deploy-*' --expires 2027-03-16
gittok token add acme --name acme-deploy-prod --repo deploy-prod --expires 2027-03-16

gittok token list --json
```

With those rules, `acme/deploy-prod` uses `acme-deploy-prod`, `acme/infra-db`
uses `acme-infra`, and `acme/app` uses `acme`. If `acme-infra` is disabled or
expired, `acme/infra-db` fails even though `acme` is enabled.

## Per-machine control

```sh
gittok deny acme --name acme-infra          # cut that org/repo on this machine
gittok allow acme --name acme-infra         # re-enable it
gittok token remove acme --name acme-infra  # delete secret and config
```

| Situation | Command |
|---|---|
| Org with a single token | `gittok allow acme`, `gittok deny acme`, `gittok token remove acme` (`--name` optional). |
| Org with several tokens | `--name` is mandatory; without it, an error lists the available names. |
| Disabled token | Helper returns no credentials and stderr says `disabled`; no fallback. |
| Expired token (local date) | Helper returns no credentials and stderr says `expired`; rotate with `--force` and a new `--expires`. |

## Git integration

```sh
gittok setup-git
git push
```

- `setup-git` sets the global `credential.helper` to `("", "!'/path/to/gittok' git-credential")`,
  clears URL-scoped helpers for managed hosts (e.g. the ones `gh` installs),
  writes a backup to `~/.config/gittok/git-helper-backup.txt` (only when
  replacing someone else's config) and sets
  `credential.https://<host>.useHttpPath = true`.
- After that, HTTPS `git push`/`fetch`/`clone` automatically ask the helper for
  credentials. If the org/repo is not allowed, git authentication fails (no
  other helper can rescue it).
- In scripts/CI, set `GIT_TERMINAL_PROMPT=0` so git never waits for interactive
  input when the helper returns no credentials.

Test the helper manually (without git):

```sh
printf 'protocol=https\nhost=github.com\npath=acme/repo.git\n\n' | gittok git-credential get
# when a token matches: username=x-access-token + password=<token>
# otherwise: empty stdout and reason on stderr (disabled, expired, ambiguous, ...)
```

If the binary is invoked through a symlink named `git-credential-gittok`, it
behaves like `gittok git-credential` (receives `get|store|erase` as its
argument).

## Diagnostics

```sh
gittok doctor
```

Checks and prints `[ok]` / `[warn]` / `[fail]` for:

- valid config and a defined machine name;
- each token: secret readable from its backend, enabled, expiry (fails when
  expired; warns when expiring within 14 days);
- static pattern conflicts per org (two catch-alls or a duplicated pattern);
- git helper configured with a previous reset marker and no helpers after it;
- no URL-scoped helpers left for managed hosts;
- `credential.https://<host>.useHttpPath = true`.

Exit code: `0` when there is no `[fail]` (even with `[warn]`), `1` on failures.
In general, any gittok error prints `error: ...` and exits `1`; the helper exits
`0` with empty stdout when there are simply no credentials to provide.

## Where data lives

| Item | Path / location | Permissions |
|---|---|---|
| Config | `~/.config/gittok/config.toml` (Linux; `ProjectDirs` on macOS/Windows) | `0600` (dir `0700`) |
| Helper backup | `~/.config/gittok/git-helper-backup.txt` | `0600` |
| Keyring secrets | OS keyring: service `gittok`, account `host/org/name` | managed by the OS |
| `file` backend secrets | `~/.local/share/gittok/secrets/<key>.age` | `0600` (dir `0700`) |
| age identity (`file`) | `~/.local/share/gittok/identity.txt` | `0600` |

Config never contains secrets. The secret key is always `host/org/name`. In the
`file` backend, `/` and `:` are encoded (`%2F`, `%3A`...).

## Quick recipes

```sh
# 1) New machine with two orgs
gittok init --machine laptop
printf '%s' "$PAT_ACME" | gittok token add acme --expires 2027-03-16
printf '%s' "$PAT_BETA" | gittok token add beta --expires 2027-03-16
gittok setup-git && gittok doctor

# 2) Second token for the same org, only for certain repos
gittok token add acme --name acme-infra --repo 'infra-*' --repo 'deploy-*' --expires 2027-03-16

# 3) Rotate a token (repeat any --repo/--expires/--note you want to keep)
gittok token add acme --name acme-infra --repo 'infra-*' --expires 2027-09-01 --force

# 4) Temporarily cut access on this machine
gittok deny acme --name acme-infra

# 5) Delete access and secret
gittok token remove acme --name acme-infra

# 6) Switch a token's backend (keyring -> file)
gittok token add acme --backend file --expires 2027-03-16 --force

# 7) Machine-readable metadata for scripts
gittok token list --json

# 8) Check which token git would use for a URL
printf 'protocol=https\nhost=github.com\npath=acme/infra-db.git\n\n' | gittok git-credential get
```
