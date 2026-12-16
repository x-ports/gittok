# gittok

Credenciales de Git por organización y por repositorio para GitHub, mediante un
git credential helper **fail-closed**. Cada máquina guarda sus propios tokens
(fine-grained PATs) y `gittok` entrega a git únicamente el token que corresponde,
o ninguno.

## Qué resuelve

- Varios tokens por organización en una misma máquina (misma cuenta de GitHub),
  cada uno con su nombre y, opcionalmente, patrones de repositorio.
- Control por máquina: solo existen los tokens que instalas en esa máquina; el
  resto de orgs no reciben credenciales.
- Selección determinista: gana la regla más específica (`repo` exacto > glob >
  todos los repos). Si hay empate, se rechaza en vez de adivinar.
- Secretos fuera del repositorio y de la config: keyring del SO por defecto, o
  fichero cifrado con age como alternativa.
- Integración con git en un paso (`gittok setup-git`) y diagnóstico (`doctor`).

## Instalación

```sh
cargo install --path /home/x/github/gittok
# o usar el binario ya compilado:
# /home/x/github/gittok/target/release/gittok
```

También funciona como symlink llamado `git-credential-gittok` (git lo invocaría
directamente si lo pones en el PATH), pero `setup-git` configura la ruta absoluta
del binario, así que no es necesario.

## Inicio rápido

```sh
gittok init --machine portatil
gittok token add acme --expires 2027-03-16          # pide el token (entrada oculta) o por stdin
gittok setup-git
gittok doctor
```

`token add` lee el token de la terminal sin mostrarlo; si stdin no es una
terminal (tubería, CI) lo lee de stdin:

```sh
printf '%s' "$GITHUB_PAT_ACME" | gittok token add acme --expires 2027-03-16
```

## Varios tokens para una misma organización

El nombre por defecto del token es el de la org (`acme`). Para añadir más tokens
a la misma org usa `--name` y, si quieres acotar por repositorio, `--repo`
(repetible, admite `*`):

```sh
gittok token add acme --name acme-infra --repo 'infra-*' --repo 'deploy-*' --expires 2027-03-16
gittok token add acme --name acme-deploy-prod --repo deploy-prod --expires 2027-03-16
gittok token list
```

Ejemplo de enrutado resultante:

| URL pedida por git              | Token usado        | Motivo                    |
|---------------------------------|--------------------|---------------------------|
| `github.com/acme/deploy-prod`   | `acme-deploy-prod` | nombre de repo exacto     |
| `github.com/acme/infra-db`      | `acme-infra`       | glob `infra-*`            |
| `github.com/acme/app`           | `acme`             | coincide con todos        |
| `github.com/acme/infra-db` si `acme-infra` está deshabilitado o caducado | ninguno | no se cae al token genérico |
| `github.com/acme/infra-db` con dos tokens `infra-*` | ninguno | ambigüedad: fail-closed |

Los tokens pueden crearse desde la misma cuenta de GitHub (`x@xscriptor.com`):
git recibe el token como `password` y `x-access-token` como `username`; lo que
identifica la cuenta y los permisos es el propio token. Detalles en
[docs/es/routing.md](docs/es/routing.md).

## Comandos

| Comando | Descripción |
|---|---|
| `gittok init [--machine NOMBRE]` | Crea `config.toml` para esta máquina. |
| `gittok token add <org> [--name N] [--host H] [--username U] [--repo PATRON]... [--expires YYYY-MM-DD] [--note TEXTO] [--backend auto\|keyring\|file] [--force] [--token-stdin]` | Añade un token; con `--force` rota el existente con ese nombre. Sin `--repo`, aplica a todos los repos de la org. |
| `gittok token list [--json]` | Lista metadatos (nunca secretos). `--json` para scripts. |
| `gittok token remove <org> [--name N] [--host H]` | Borra el token y su secreto. |
| `gittok allow <org> [--name N]` / `gittok deny <org> [--name N]` | Habilita o deshabilita un token en esta máquina sin borrar el secreto. |
| `gittok setup-git` | Configura git global: helper `gittok` fail-closed y `useHttpPath` para los hosts configurados. |
| `gittok doctor` | Comprueba config, secretos, conflictos de reglas, caducidad y configuración de git. |
| `gittok git-credential get\|store\|erase` | Protocolo interno que git invoca. `store`/`erase` no hacen nada. |

Cuando una org tiene varios tokens, `allow`, `deny` y `token remove` exigen
`--name`; si solo hay uno, `--name` es opcional. Los repos remotos deben ser
HTTPS (`https://github.com/org/repo.git`); los remotos SSH no pasan por el
helper.

Para que un push (`git push`) funcione automáticamente basta con haber ejecutado
`gittok setup-git` una vez: git llama al helper, este devuelve el token adecuado
y, si la org/repo no está configurada, deshabilitada, caducada o es ambigua, git
falla la autenticación (no hay otros helpers que la rescaten). En entornos no
interactivos conviene además `GIT_TERMINAL_PROMPT=0`.

## Dónde se guarda

- Config: `~/.config/gittok/config.toml` (Linux; `ProjectDirs` en macOS/Windows).
- Secreto (por defecto): keyring del SO, servicio `gittok`, cuenta
  `host/org/name`.
- Secreto (backend `file`): `~/.local/share/gittok/secrets/<clave>.age` cifrado
  con age (identidad post-cuántica híbrida en `~/.local/share/gittok/identity.txt`).
- Backup de helpers de git reemplazados por `setup-git`:
  `~/.config/gittok/git-helper-backup.txt`.
- Permisos: directorios `0700`, ficheros `0600`.

## Documentación

Español (`docs/es/`):

- [Cheatsheet](docs/es/cheatsheet.md): todos los comandos y opciones con su propósito y recetas rápidas.
- [Arquitectura](docs/es/architecture.md): capas, carpetas, flujo del helper, escrituras atómicas y esquema de config.
- [Enrutado](docs/es/routing.md): reglas de selección de token, patrones, precedencia y conflictos.
- [Seguridad](docs/es/security.md): modelo de amenaza, controles, rotación y limitaciones conocidas.

English (`docs/en/`):

- [Cheatsheet](docs/en/cheatsheet.md): every command and option with its purpose, plus quick recipes.
- [Architecture](docs/en/architecture.md): layers, folders, helper flow, atomic writes and config schema.
- [Routing](docs/en/routing.md): token selection rules, patterns, precedence and conflicts.
- [Security](docs/en/security.md): threat model, controls, rotation and known limitations.

## Desarrollo

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```
