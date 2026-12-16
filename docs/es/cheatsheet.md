# Cheatsheet de gittok

Referencia rápida de todos los comandos y opciones. Detalle completo en
[architecture.md](architecture.md), [routing.md](routing.md) y
[security.md](security.md).

## Conceptos clave

- Cada token tiene un **nombre** único por máquina; si no pasas `--name`, el
  nombre es el de la organización (`--name` se normaliza a minúsculas).
- Puedes tener **varios tokens para la misma org** en la misma máquina (misma
  cuenta de GitHub u otra): cada uno con su nombre y, opcionalmente, `--repo`.
- Sin `--repo`, el token aplica a **todos** los repos de la org. Con `--repo`,
  solo a los que casen (`*` es el único comodín; `infra-*`, `deploy-prod`).
- El helper entrega el token **más específico** que case: nombre exacto > glob
  con más literales > todos. Si hay empate (ambiguo), el token elegido está
  deshabilitado/caducado/sin secreto, o la org/repo no está configurada, **no
  entrega credenciales y no cae a un token más genérico** (fail-closed).
- Solo se usan remotos HTTPS (`https://github.com/org/repo.git`). Los remotos
  SSH no pasan por el helper.
- El `username` por defecto es `x-access-token`; GitHub identifica la cuenta por
  el token, no por ese usuario.

## Puesta en marcha

```sh
gittok init --machine portatil
gittok token add acme --expires 2027-03-16
gittok setup-git
gittok doctor
```

| Comando | Para qué sirve |
|---|---|
| `gittok --help` / `gittok -h` | Ayuda general y lista de subcomandos. |
| `gittok --version` / `-V` | Muestra la versión. |
| `gittok <comando> --help` | Ayuda detallada de un subcomando. |
| `gittok init [--machine NOMBRE]` | Crea `~/.config/gittok/config.toml` para esta máquina. Sin `--machine` usa el hostname. Si ya existe, lo muestra y sale sin tocarlo. |
| `gittok token add <org> [opciones]` | Guarda un token nuevo o rota uno existente (`--force`). Imprime nombre, org, repos, backend y caducidad; nunca el token. |
| `gittok token list [--json]` | Lista tokens de esta máquina (nombre, host, org, repos, usuario, backend, estado, caducidad, nota). `--json` para scripts; nunca incluye secretos. |
| `gittok token remove <org> [--name N] [--host H]` | Borra el token y su secreto del backend. Exige `--name` si la org tiene varios tokens. |
| `gittok allow <org> [--name N] [--host H]` | Reactiva un token deshabilitado sin volver a introducirlo. |
| `gittok deny <org> [--name N] [--host H]` | Deshabilita un token en esta máquina sin borrar el secreto (reversible con `allow`). |
| `gittok setup-git` | Configura git global: borra helpers previos (globales y URL-scoped de los hosts gestionados), deja reset vacío + helper de gittok, activa `useHttpPath` y hace backup de lo reemplazado. |
| `gittok doctor` | Comprueba config, secretos, caducidad, conflictos de patrones y configuración de git. Sale con `1` si hay algún `[fail]`. |
| `gittok git-credential get\|store\|erase` | Punto de entrada del protocolo de git (lo invoca el helper configurado). `store` y `erase` no hacen nada. |

## Opciones de `gittok token add`

```sh
gittok token add <ORG>
  [--host HOST]                 # por defecto github.com (GHES: tu host)
  [--name NOMBRE]               # por defecto: <org> en minúsculas; único por máquina
  [--username USUARIO]          # por defecto x-access-token
  [--repo PATRON]...            # repetible; sin esta opción = todos los repos de la org
  [--expires YYYY-MM-DD]        # gittok deja de usar el token desde el día siguiente a esa fecha (UTC)
  [--note TEXTO]                # nota libre para 'token list'
  [--backend auto|keyring|file] # por defecto auto: keyring del SO, si no fichero cifrado
  [--force]                     # rota el token existente con ese nombre
  [--token-stdin]               # fuerza lectura por stdin aunque la terminal sea interactiva
```

| Opción | Para qué sirve |
|---|---|
| `--host HOST` | Host de GitHub (github.com o tu GHES). Se normaliza a minúsculas y sin `:443`. |
| `--name NOMBRE` | Identificador del token en la máquina. Permite varios tokens por org (`acme`, `acme-infra`, `acme-ci`...). |
| `--username USUARIO` | `username=` que se entrega a git. |
| `--repo PATRON` | Patrón de repositorio dentro de la org (`repo`, `repo-*`, `*`); se puede repetir. No admite `**`, `?`, `/` ni mayúsculas. |
| `--expires YYYY-MM-DD` | Caducidad local declarada; al pasar la fecha el helper rechaza el token y `doctor` lo marca. No puede ser una fecha pasada al añadir. |
| `--note TEXTO` | Texto informativo (sin caracteres de control). |
| `--backend auto\|keyring\|file` | Dónde guardar el secreto. `auto` prefiere keyring y avisa si cae a `file`. |
| `--force` | Rota el token con ese nombre: sustituye secreto, patrones, caducidad y nota; conserva `enabled`. Si no se repiten `--repo`/`--expires`/`--note`, quedan vacíos. |
| `--token-stdin` | Fuerza leer el token de stdin (útil si stdin es TTY o para scripts). |

El token se lee **nunca por argumentos**: si stdin no es una terminal (tubería)
se lee de stdin; si es interactiva se pide oculto con `rpassword`.

```sh
# interactivo (entrada oculta)
gittok token add acme --expires 2027-03-16

# por tubería / CI
printf '%s' "$GITHUB_PAT" | gittok token add acme --expires 2027-03-16
```

## Varios tokens para la misma organización

```sh
# token genérico para todos los repos (nombre = "acme")
gittok token add acme --expires 2027-03-16

# tokens específicos con nombre propio
gittok token add acme --name acme-infra --repo 'infra-*' --repo 'deploy-*' --expires 2027-03-16
gittok token add acme --name acme-deploy-prod --repo deploy-prod --expires 2027-03-16

gittok token list --json
```

Con esas reglas, `acme/deploy-prod` usa `acme-deploy-prod`, `acme/infra-db` usa
`acme-infra` y `acme/app` usa `acme`. Si `acme-infra` está deshabilitado o
caducado, `acme/infra-db` falla aunque `acme` esté activo.

## Control por máquina

```sh
gittok deny acme --name acme-infra     # corta esa org/repo en esta máquina
gittok allow acme --name acme-infra    # lo vuelve a habilitar
gittok token remove acme --name acme-infra  # borra secreto y config
```

| Situación | Comando |
|---|---|
| Org con un solo token | `gittok allow acme`, `gittok deny acme`, `gittok token remove acme` (`--name` opcional). |
| Org con varios tokens | Obligatorio `--name`; sin él, error listando los nombres disponibles. |
| Token deshabilitado | El helper no da credenciales y stderr indica `disabled`; no hay fallback. |
| Token caducado (fecha local) | El helper no da credenciales y stderr indica `expired`; rotar con `--force` y nueva `--expires`. |

## Integración con Git

```sh
gittok setup-git
git push
```

- `setup-git` deja `credential.helper` global como `("", "!'/ruta/a/gittok' git-credential")`,
  elimina helpers URL-scoped de los hosts configurados (p. ej. los de `gh`),
  guarda backup en `~/.config/gittok/git-helper-backup.txt` (solo si reemplaza
  algo ajeno) y pone `credential.https://<host>.useHttpPath = true`.
- Tras eso, `git push`/`fetch`/`clone` por HTTPS piden credenciales
  automáticamente al helper. Si la org/repo no está permitida, git falla la
  autenticación (no hay otros helpers que la rescaten).
- En scripts/CI añade `GIT_TERMINAL_PROMPT=0` para que git no espere entrada
  interactiva cuando el helper no devuelve credenciales.

Probar el helper a mano (sin git):

```sh
printf 'protocol=https\nhost=github.com\npath=acme/repo.git\n\n' | gittok git-credential get
# salida si hay token: username=x-access-token + password=<token>
# si no: stdout vacío y motivo en stderr (disabled, expired, ambiguous, ...)
```

Si el binario se invoca mediante un symlink llamado `git-credential-gittok`,
equivale a `gittok git-credential` (recibe `get|store|erase` como argumento).

## Diagnóstico

```sh
gittok doctor
```

Comprueba e imprime `[ok]` / `[warn]` / `[fail]` para:

- config válida y máquina definida;
- cada token: secreto legible en su backend, habilitado, caducidad (falla si
  caducado; avisa si expira en ≤14 días);
- conflictos estáticos de patrones por org (dos catch-all o patrón duplicado);
- helper de git configurado con reset previo y sin helpers posteriores;
- ausencia de helpers URL-scoped para los hosts gestionados;
- `credential.https://<host>.useHttpPath = true`.

Código de salida: `0` si no hay `[fail]` (aunque haya `[warn]`), `1` si hay
fallos. En general, cualquier error de gittok imprime `error: ...` y sale con
`1`; el helper devuelve `0` con stdout vacío cuando simplemente no hay
credenciales que dar.

## Dónde se guarda

| Elemento | Ruta / ubicación | Permisos |
|---|---|---|
| Config | `~/.config/gittok/config.toml` (Linux; `ProjectDirs` en macOS/Windows) | `0600` (dir `0700`) |
| Backup de helpers | `~/.config/gittok/git-helper-backup.txt` | `0600` |
| Secretos con keyring | Keyring del SO: servicio `gittok`, cuenta `host/org/nombre` | gestionado por el SO |
| Secretos backend `file` | `~/.local/share/gittok/secrets/<clave>.age` | `0600` (dir `0700`) |
| Identidad age (`file`) | `~/.local/share/gittok/identity.txt` | `0600` |

La config no contiene secretos. La clave de secreto siempre es
`host/org/nombre`. En backend `file`, `/` y `:` se codifican (`%2F`, `%3A`...).

## Recetas rápidas

```sh
# 1) Máquina nueva con dos orgs
gittok init --machine portatil
printf '%s' "$PAT_ACME" | gittok token add acme --expires 2027-03-16
printf '%s' "$PAT_BETA" | gittok token add beta --expires 2027-03-16
gittok setup-git && gittok doctor

# 2) Segundo token para la misma org, solo para ciertos repos
gittok token add acme --name acme-infra --repo 'infra-*' --repo 'deploy-*' --expires 2027-03-16

# 3) Rotar un token (repite --repo/--expires/--note que quieras conservar)
gittok token add acme --name acme-infra --repo 'infra-*' --expires 2027-09-01 --force

# 4) Cortar acceso temporalmente en esta máquina
gittok deny acme --name acme-infra

# 5) Eliminar el acceso y el secreto
gittok token remove acme --name acme-infra

# 6) Cambiar de backend un token (keyring -> file)
gittok token add acme --backend file --expires 2027-03-16 --force

# 7) Ver metadatos para scripts
gittok token list --json

# 8) Comprobar qué token usaría git para una URL
printf 'protocol=https\nhost=github.com\npath=acme/infra-db.git\n\n' | gittok git-credential get
```
