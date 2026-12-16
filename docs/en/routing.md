# Token routing

## Input and target

Git calls `gittok git-credential get` with `key=value` lines on stdin. It uses
`protocol`, `host`, `path`, `url` (if git sends `url=`, host, path and scheme
are extracted from it). A target is built from `host` and `path`:

- `host`: normalized to lowercase; `:443` is stripped.
- `path`: trim `/`, strip `.git` suffix and split on `/`.
  - first segment -> `org` (lowercased)
  - second segment -> `repo` (lowercased), optional
  - if extra segments are present, the target is rejected (no guessing)
- Invalid names (spaces, characters outside `[a-z0-9._-]`, etc.) -> no target ->
  no credentials.

Only `protocol=https` is accepted; any other scheme is rejected with a message
on stderr. A target with no matching token produces no output and no message.

## Repository patterns

Each token has a `repos` list (normalized to lowercase):

- Empty list -> matches **all** repositories in the org (and a request without a
  repo).
- `*` -> wildcard for any sequence (also catch-all).
- Without `*` -> exact repository name.
- Only `*` is supported; no `**`, `?`, `/`, spaces or uppercase in config.
  Maximum length 100. The list is deduplicated when adding.

## Specificity and selection

For each token in `(host, org)`, its best score across its patterns is computed:

| Match | Score |
|---|---|
| catch-all (empty list or `*`) | `0` |
| glob with `*` | `100 + number of literal characters` |
| exact name | `10000 + length` |

Resulting order: exact > glob with more literals > catch-all.

Algorithm (`domain::routing::select`):

1. Filter tokens with the same `host` and `org`.
2. For each token, compute the best score matching the requested `repo`.
3. Pick the maximum score.
4. If a single token has it -> selected.
5. If two or more have it -> **ambiguity**: no credentials are returned and the
   reason is printed on stderr.
6. If none match -> no credentials, silently.

After selection, `credential::lookup` checks the selected token's state:

- `enabled = false` -> refused.
- `expires` before today (UTC) or invalid date -> refused.
- secret missing in its backend -> refused.

**There is no fallback to a less specific token**: if the exact token for
`deploy-prod` is disabled or expired, `acme/deploy-prod` fails even if an
enabled catch-all token for the org exists. That way a disabled specific rule
does not accidentally widen permissions. Selection considers
disabled/expired tokens when deciding precedence; state filtering happens
afterwards.

## Example

```sh
gittok token add acme --name acme-all --expires 2027-03-16              # all repos
gittok token add acme --name acme-infra --repo 'infra-*' --expires 2027-03-16
gittok token add acme --name acme-deploy --repo deploy-prod --expires 2027-03-16
```

| Request | Selected |
|---|---|
| `acme/deploy-prod.git` | `acme-deploy` (exact) |
| `acme/infra-db.git` | `acme-infra` (glob) |
| `acme/infra.git` | `acme-all` (`infra-*` requires the hyphen) |
| `acme/app.git` | `acme-all` |
| `acme` (no repo) | `acme-all` (specific patterns do not apply) |
| `ACME/INFRA-DB.git` | `acme-infra` (lowercased) |

Ambiguity: if you add `acme --name acme-infra2 --repo 'infra-*'`, then
`acme/infra-db.git` has two tokens scoring `100+6` -> refused; `acme/app.git`
still uses `acme-all` because the `infra-*` patterns do not match.

## Conflicts detected by `doctor`

`doctor` looks for static conflicts per `(host, org)`:

- two tokens that both match everything (`repos` empty or containing `*`);
- two tokens with the same exact or glob pattern.

Ties between different globs with the same number of literals that match the
same repo (e.g. `a*` and `*b` on `ab`) are not enumerated statically, but the
helper refuses them as ambiguous at request time. `doctor` also validates the
whole config on load.

## Practical notes

- Tokens are fine-grained PATs created by the same account or another one:
  GitHub authenticates by token, not by the `username` git sends
  (`x-access-token` by default, configurable with `--username`).
- `gittok` patterns should mirror the repositories that PAT is allowed to access
  on GitHub; GitHub still enforces the actual permissions.
- A repository pattern does not restrict anonymous public reads: if an org is not
  configured, git gets no credentials, but a public repo can still be cloned
  without authentication.
