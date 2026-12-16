# Security

## Assets and goal

- **Tokens**: fine-grained PATs (one or several per org and machine).
- **Config**: token metadata and routing rules (no secrets).
- **Credentials seen by git**: they must only be handed to the right
  host/org/repo, over HTTPS, and only if the token is enabled, unexpired and
  unambiguous.

The goal is to control which credentials exist and are used on each machine,
reduce the blast radius of a leaked token, and avoid silent failures that end up
handing out a broader token than intended.

## Secret storage

- **Default backend: OS keyring** (macOS Keychain, Windows Credential Manager,
  Secret Service on Linux), service `gittok`, account `host/org/name`. `--backend auto`
  probes the keyring with a roundtrip and falls back to the encrypted file only
  when it is unavailable (with a warning on stderr).
- **`file` backend**: each secret is encrypted with age using a hybrid
  post-quantum identity (`age::pq`, ML-KEM768+X25519) and stored in
  `~/.local/share/gittok/secrets/<key>.age` with `0600` permissions. The identity
  lives in `~/.local/share/gittok/identity.txt` with `0600`; directories are
  `0700`.
- Config (`~/.config/gittok/config.toml`) never contains secrets and is also
  written with `0600`.
- Secret keys include `host/org/name`; for files they are encoded without
  collisions (`/` -> `%2F`, `:` -> `%3A`, etc.).

## Secret handling

- The token is never passed on command-line arguments (it does not show up in
  `ps`): it is read from stdin or with a hidden prompt (`rpassword`).
- Token buffers are wrapped in `Zeroizing` so they are wiped on drop.
- The token is never printed, not in `token list` (table or `--json`), not in
  `doctor`, not in error messages. Metadata output only shows name, host, org,
  repos, username, backend, state and expiry.
- `git-credential store` and `erase` consume the input and persist nothing: git
  cannot overwrite gittok's store.
- `setup-git` backs up previous helpers in
  `~/.config/gittok/git-helper-backup.txt` (`0600`). That file copies the
  replaced helper configuration (commands, not gittok tokens); if an old helper
  embedded a secret, the backup is also `0600`.

## Fail-closed policy

- Only `https`: any other protocol is refused.
- Strict validation of host, org, repo, token name, patterns and username;
  everything is lowercased and paths with extra segments are rejected.
- The most specific rule wins; an ambiguity (specificity tie) returns no
  credentials.
- A disabled, expired or secret-less specific token blocks that repo: it does
  not fall back to a broader token.
- `--expires` is a local control: once the date passes, the helper stops using
  the token even if GitHub still accepts it. `doctor` fails when an enabled token
  is expired.
- Unknown token for the org/repo -> no output and no message (config is not
  disclosed); disabled/expired/ambiguous/secret-less token -> explanatory
  message on stderr and no credentials on stdout.
- Invalid or unreadable config -> error; the helper hands out nothing.

## Git integration

`gittok setup-git`:

1. Reads global helpers (`credential.helper`) and URL-scoped helpers for each
   managed host (`credential.https://<host>.helper`), which is where tools like
   `gh` usually configure themselves.
2. Backs up whatever it replaces (if it was not already gittok's).
3. Deletes both kinds of helpers and leaves, in this order, an empty reset plus
   the helper `!<'absolute path to gittok'> git-credential`.
4. Enables `credential.https://<host>.useHttpPath = true` so the helper sees
   `org/repo.git`.

Thus for an unmanaged org there is no later helper that could supply
credentials. `doctor` verifies:

- this executable's helper is configured and preceded by the reset marker;
- no non-empty helpers come after gittok;
- no URL-scoped helpers remain for managed hosts;
- `useHttpPath` is enabled;
- every token has a readable secret and a valid date, and there are no static
  pattern conflicts.

Recommendations: use HTTPS remotes (SSH bypasses the helper) and
`GIT_TERMINAL_PROMPT=0` in scripts/CI so a credential failure does not sit
waiting for interactive input.

## Rotation and revocation

- One PAT per machine and org (or per machine, org and purpose): if a laptop is
  lost or leaked, revoke only that token on GitHub.
- Local rotation: `gittok token add <org> --name <n> --force` (keeps the
  enabled/disabled state and replaces patterns, expiry and secret; with rollback
  if saving config fails).
- Cut access on a machine without deleting the token: `gittok deny <org> --name <n>`
  (reversible with `allow`).
- Remove permanently: `gittok token remove <org> --name <n>` (deletes secret and
  config; with the `file` backend the `.age` file is removed).
- If `identity.txt` in the `file` backend is lost, encrypted secrets cannot be
  decrypted: remove and re-add the tokens on that machine.

## Known limitations

- It is a local control: a user with a shell on the machine can read the
  keyring, run `gittok token list` (metadata) or use git with the configured
  tokens. It does not protect against malicious code execution in the same
  account.
- In the `file` backend the age identity lives on the same machine as the
  ciphertexts: it protects accidental copies/backups and reading the secrets
  file, not a full local-user compromise.
- Git may have repository-local config (`credential.helper` in `.git/config`)
  that adds helpers; `doctor` only inspects global config.
- GitHub enforces the PAT's real permissions (selected repositories and
  permissions, org policies/approval, SSO if applicable); `gittok` chooses which
  token to hand out, it does not grant permissions.
- Tokens may briefly exist in memory in the helper process and in git; this is
  minimized with `Zeroizing` and by never writing or logging them.
