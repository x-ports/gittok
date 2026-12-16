# Arquitectura

`gittok` separa reglas puras, persistencia, integración con git y CLI en
carpetas pequeñas con una única responsabilidad cada una. La regla de
dependencias es unidireccional:

```
main -> cli -> commands -> domain
                    |  \-> config / store / git / credential / util -> util
                    \-> credential
```

`domain` no hace E/S ni llama a procesos externos: es donde viven el modelo, la
validación y el algoritmo de enrutado, y se puede probar sin tocar disco.

## Mapa de carpetas

| Ruta | Responsabilidad |
|---|---|
| `src/main.rs` | Entrada mínima: detecta si se invoca como `git-credential-gittok`, parsea CLI y traduce errores a código de salida. |
| `src/cli/` | Definición de argumentos con clap (`mod.rs`) y tipos/argumentos por comando (`args.rs`). No ejecuta lógica. |
| `src/commands/` | Orquestación de cada subcomando: `init`, `token_add`, `token_list`, `token_remove`, `toggle` (allow/deny), `setup_git`, `doctor` (con `tokens.rs` y `git_checks.rs`), `select.rs` (resolver `--name`) y `report.rs`. |
| `src/domain/` | Modelo y reglas puras: `config.rs` (modelo `Config`), `token.rs` (`TokenEntry`), `naming.rs` (validación/normalización), `date.rs` (fechas), `routing/` (`mod.rs` target y selección, `pattern.rs` globs y especificidad, `conflicts.rs` conflictos estáticos). |
| `src/config/` | Persistencia de `config.toml`: cargar, validar, guardar de forma atómica, nombre de máquina por defecto. |
| `src/store/` | Secretos: `mod.rs` (interfaz y elección de backend), `os_keyring.rs`, `encrypted_file.rs`, `keycodec.rs` (codificación segura de claves para nombres de fichero). |
| `src/git/` | Integración con el binario `git`: `mod.rs` (config global, `useHttpPath`, helpers), `helper.rs` (snippet del helper y estado), `setup.rs` (reemplazo fail-closed con backup). |
| `src/credential/` | Protocolo de credenciales de git: `protocol.rs` (parseo de petición y respuesta) y `mod.rs` (lookup con `domain::routing` + `store`, y `run_helper`). |
| `src/util/` | Utilidades sin dominio: `paths.rs`, `fs.rs` (escritura atómica y permisos), `input.rs` (lectura de token), `table.rs`. |
| `tests/` | Pruebas de integración por área: `cli_lifecycle.rs`, `cli_routing.rs`, `cli_validation.rs`, `git_integration.rs`, `doctor.rs`, `domain_rules.rs`, `storage_unit.rs` y `common/` (sandbox aislado). |
| `docs/` | Esta documentación y los documentos de enrutado y seguridad. |

## Flujo de `git-credential get`

1. Git envía por stdin `protocol`, `host`, `path` (`org/repo.git`, gracias a
   `useHttpPath`) o `url`.
2. `credential::protocol` parsea la petición y construye un `Target`
   (`domain::routing::target_from_host_path`), normalizando a minúsculas y
   rechazando formas inesperadas.
3. `credential::lookup` exige `https`, selecciona token con `domain::routing::select`
   y comprueba estado: habilitado, fecha de caducidad y secreto presente.
4. Solo si todo es válido, `store::get_secret` recupera el secreto (keyring o
   fichero cifrado) y se escribe `username`/`password` en stdout. Cualquier otro
   caso deja stdout vacío y, si procede, explica el motivo por stderr.
5. `store` y `erase` consumen stdin y no hacen nada: gittok no deja que git
   sobrescriba su almacén.

## Configuración (versión 2)

```toml
version = 2
machine = "portatil"

[tokens.acme]                 # nombre del token (clave del mapa)
host = "github.com"
org = "acme"
username = "x-access-token"
backend = "keyring"
enabled = true
# repos vacío/ausente = todos los repositorios de la org
expires = "2027-03-16"
note = "token fine-grained por máquina"

[tokens.acme-infra]
host = "github.com"
org = "acme"
username = "x-access-token"
backend = "file"
enabled = true
repos = ["infra-*", "deploy-*"]
expires = "2027-03-16"
```

- `Config::validate()` se ejecuta al cargar y antes de guardar: versión, máquina,
  nombres normalizados en minúsculas, hosts/orgs/patrones válidos, usuario no
  vacío y fechas parseables. Un fichero inválido hace fallar el comando (y al
  helper, que falla cerrado sin dar credenciales).
- La versión 1 (un token por `host/org`) ya no se acepta: `gittok` nació en
  versión 2 para soportar varios tokens por org; un config v1 da un error claro.
- La clave de secreto es `host/org/nombre`; nunca se guarda en `config.toml`.

## Atomicidad y persistencia

- **Config**: se serializa y se escribe en un fichero temporal en el mismo
  directorio, `fsync`, permisos `0600` y `rename` atómico sobre `config.toml`;
  el directorio queda `0700`. Nunca queda un config a medias.
- **Alta/rotación de token**: se valida todo antes de tocar nada; se lee el
  secreto anterior (si existía) para poder restaurarlo; se escribe el nuevo
  secreto; se guarda la config de forma atómica. Si guardar la config falla, se
  hace rollback del secreto (restaura el anterior o borra el nuevo) y se
  informa del error. Si el backend cambia (keyring <-> file), tras guardar la
  config con éxito se borra el secreto antiguo.
- **Borrado**: primero se borra el secreto (idempotente) y después se guarda la
  config; si el borrado del secreto falla no se toca la config. Si fallara el
  guardado posterior, el token quedaría listado sin secreto y el helper lo
  rechazaría (fail-closed), pudiendo reintentarse el borrado.
- **Secretos de fichero**: escritura atómica con permisos `0600`; identidad age
  generada y guardada con `0600`; directorios `0700`.
- **Backup de helpers**: se añade (append) con permisos `0600` solo cuando
  `setup-git` va a reemplazar configuración que no es de gittok.

## Errores y códigos de salida

- `main` imprime `error: ...` con la cadena de contexto y devuelve `1`.
- El helper devuelve `0` cuando no hay credenciales (stdout vacío) y escribe el
  motivo en stderr; devuelve error si no puede leer/validar su propio estado
  (config corrupta, backend inaccesible), lo que también impide dar credenciales.
- `doctor` devuelve `1` si hay alguna comprobación `[fail]`; los `[warn]` no
  fallan.
