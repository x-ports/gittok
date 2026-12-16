# Architecture

`gittok` separates pure rules, persistence, git integration and CLI into small
folders with a single responsibility each. The dependency rule is
unidirectional:

```
main -> cli -> commands -> domain
                    |  \-> config / store / git / credential / util -> util
                    \-> credential
```

`domain` performs no I/O and calls no external processes: it holds the model,
validation and routing algorithm, and can be tested without touching disk.

## Folder map

| Path | Responsibility |
|---|---|
| `src/main.rs` | Minimal entrypoint: detects invocation as `git-credential-gittok`, parses the CLI and maps errors to an exit code. |
| `src/cli/` | clap argument definitions (`mod.rs`) and per-command args/types (`args.rs`). Runs no logic. |
| `src/commands/` | Orchestration for each subcommand: `init`, `token_add`, `token_list`, `token_remove`, `toggle` (allow/deny), `setup_git`, `doctor` (with `tokens.rs` and `git_checks.rs`), `select.rs` (resolve `--name`) and `report.rs`. |
| `src/domain/` | Pure model and rules: `config.rs` (`Config` model), `token.rs` (`TokenEntry`), `naming.rs` (validation/normalization), `date.rs` (dates), `routing/` (`mod.rs` target and selection, `pattern.rs` globs and specificity, `conflicts.rs` static conflicts). |
| `src/config/` | Persistence of `config.toml`: load, validate, save atomically, default machine name. |
| `src/store/` | Secrets: `mod.rs` (interface and backend selection), `os_keyring.rs`, `encrypted_file.rs`, `keycodec.rs` (collision-free encoding of keys for filenames). |
| `src/git/` | Integration with the `git` binary: `mod.rs` (global config, `useHttpPath`, helpers), `helper.rs` (helper snippet and status), `setup.rs` (fail-closed replacement with backup). |
| `src/credential/` | Git credential protocol: `protocol.rs` (request parsing and response) and `mod.rs` (lookup via `domain::routing` + `store`, and `run_helper`). |
| `src/util/` | Domain-free utilities: `paths.rs`, `fs.rs` (atomic writes and permissions), `input.rs` (token reading), `table.rs`. |
| `tests/` | Integration tests per area: `cli_lifecycle.rs`, `cli_routing.rs`, `cli_validation.rs`, `git_integration.rs`, `doctor.rs`, `domain_rules.rs`, `storage_unit.rs` and `common/` (isolated sandbox). |
| `docs/` | This documentation plus the routing and security documents. |

## `git-credential get` flow

1. Git sends `protocol`, `host`, `path` (`org/repo.git`, thanks to
   `useHttpPath`) or `url` on stdin.
2. `credential::protocol` parses the request and builds a `Target`
   (`domain::routing::target_from_host_path`), normalizing to lowercase and
   rejecting unexpected shapes.
3. `credential::lookup` requires `https`, selects a token with
   `domain::routing::select`, and checks state: enabled, expiry date and secret
   presence.
4. Only if everything is valid, `store::get_secret` retrieves the secret
   (keyring or encrypted file) and writes `username`/`password` to stdout. In
   every other case stdout stays empty and, when appropriate, the reason is
   printed on stderr.
5. `store` and `erase` consume stdin and do nothing: gittok does not let git
   overwrite its store.

## Configuration (version 2)

```toml
version = 2
machine = "laptop"

[tokens.acme]                 # token name (map key)
host = "github.com"
org = "acme"
username = "x-access-token"
backend = "keyring"
enabled = true
# empty/absent repos = all repositories in the org
expires = "2027-03-16"
note = "per-machine fine-grained token"

[tokens.acme-infra]
host = "github.com"
org = "acme"
username = "x-access-token"
backend = "file"
enabled = true
repos = ["infra-*", "deploy-*"]
expires = "2027-03-16"
```

- `Config::validate()` runs on load and before save: version, machine,
  lowercase-normalized names, valid hosts/orgs/patterns, non-empty username and
  parseable dates. An invalid file makes the command fail (and makes the helper
  fail closed without credentials).
- Version 1 (one token per `host/org`) is no longer accepted: `gittok` starts at
  version 2 to support several tokens per org; a v1 config yields a clear error.
- The secret key is `host/org/name`; it is never stored in `config.toml`.

## Atomicity and persistence

- **Config**: serialized into a temporary file in the same directory, `fsync`,
  `0600` permissions and atomic `rename` over `config.toml`; the directory is
  `0700`. A half-written config never exists.
- **Token add/rotate**: everything is validated before touching anything; the
  previous secret (if any) is read so it can be restored; the new secret is
  written; config is saved atomically. If saving config fails, the secret is
  rolled back (restore previous or delete new) and the error is reported. If
  the backend changes (keyring <-> file), the old secret is deleted after config
  is saved successfully.
- **Removal**: the secret is deleted first (idempotent) and config is saved
  afterwards; if secret deletion fails config is untouched. If the later save
  failed, the token would remain listed without a secret and the helper would
  refuse it (fail-closed), and removal can be retried.
- **File secrets**: atomic writes with `0600`; age identity generated and stored
  with `0600`; directories `0700`.
- **Helper backup**: appended with `0600` only when `setup-git` is about to
  replace configuration that is not gittok's own.

## Errors and exit codes

- `main` prints `error: ...` with the context chain and returns `1`.
- The helper returns `0` when there are no credentials (empty stdout) and writes
  the reason to stderr; it returns an error if it cannot read/validate its own
  state (corrupt config, unreachable backend), which also prevents handing out
  credentials.
- `doctor` returns `1` if any check is `[fail]`; `[warn]` does not fail.
