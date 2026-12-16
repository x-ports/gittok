# Enrutado de tokens

## Entrada y objetivo

Git llama a `gittok git-credential get` con líneas `clave=valor` por stdin. Se
usan `protocol`, `host`, `path`, `url` (si git manda `url=`, se extraen host,
path y esquema de ahí). A partir de `host` y `path` se construye el objetivo:

- `host`: normalizado a minúsculas; se quita `:443`.
- `path`: se recortan `/`, se quita el sufijo `.git` y se parte por `/`.
  - primer segmento -> `org` (se pasa a minúsculas)
  - segundo segmento -> `repo` (se pasa a minúsculas), opcional
  - si hay más segmentos, el objetivo se rechaza (no se adivina)
- Nombres inválidos (espacios, caracteres fuera de `[a-z0-9._-]`, etc.) ->
  sin objetivo -> sin credenciales.

Solo se acepta `protocol=https`; cualquier otro esquema se rechaza con mensaje
por stderr. Un objetivo sin token que coincida no produce salida ni mensaje.

## Patrones de repositorio

Cada token tiene una lista `repos` (normalizada a minúsculas):

- Lista vacía -> coincide con **todos** los repositorios de la org (y con una
  petición sin repo).
- `*` -> comodín de cualquier secuencia (también catch-all).
- Sin `*` -> nombre de repositorio exacto.
- Solo se admite `*`; no `**`, `?`, `/`, espacios ni mayúsculas en config.
  Longitud máxima 100. La lista se deduplica al añadir.

## Especificidad y selección

Para cada token de `(host, org)` se calcula su mejor puntuación entre sus
patrones:

| Coincidencia | Puntuación |
|---|---|
| catch-all (lista vacía o `*`) | `0` |
| glob con `*` | `100 + nº de caracteres literales` |
| nombre exacto | `10000 + longitud` |

Orden resultante: exacto > glob con más literales > catch-all.

Algoritmo (`domain::routing::select`):

1. Filtrar tokens con el mismo `host` y `org`.
2. Para cada token, calcular la mejor puntuación que case con el `repo` pedido.
3. Elegir la puntuación máxima.
4. Si un solo token la obtiene -> seleccionado.
5. Si dos o más la obtienen -> **ambigüedad**: no se devuelven credenciales y se
   explica por stderr.
6. Si ninguno coincide -> sin credenciales, silencioso.

Después de seleccionar, `credential::lookup` comprueba el estado del token
elegido:

- `enabled = false` -> se rechaza.
- `expires` anterior a hoy (UTC) o fecha inválida -> se rechaza.
- secreto ausente en su backend -> se rechaza.

**No hay fallback a un token menos específico**: si el token exacto de
`deploy-prod` está deshabilitado o caducado, `acme/deploy-prod` falla aunque
exista un token genérico de la org habilitado. Así una regla específica
deshabilitada no amplía permisos por accidente. La selección tiene en cuenta
tokens deshabilitados/caducados para decidir la precedencia; el filtro de estado
ocurre después.

## Ejemplo

```sh
gittok token add acme --name acme-all --expires 2027-03-16              # todos
gittok token add acme --name acme-infra --repo 'infra-*' --expires 2027-03-16
gittok token add acme --name acme-deploy --repo deploy-prod --expires 2027-03-16
```

| Petición | Seleccionado |
|---|---|
| `acme/deploy-prod.git` | `acme-deploy` (exacto) |
| `acme/infra-db.git` | `acme-infra` (glob) |
| `acme/infra.git` | `acme-all` (`infra-*` exige el guion) |
| `acme/app.git` | `acme-all` |
| `acme` (sin repo) | `acme-all` (los patrones específicos no aplican) |
| `ACME/INFRA-DB.git` | `acme-infra` (se normaliza a minúsculas) |

Ambigüedad: si se añade `acme --name acme-infra2 --repo 'infra-*'`, entonces
`acme/infra-db.git` tiene dos tokens con puntuación `100+6` -> se rechaza;
`acme/app.git` sigue usando `acme-all` porque los `infra-*` no casan.

## Conflictos detectados por `doctor`

`doctor` busca conflictos estáticos por `(host, org)`:

- dos tokens que ambos coinciden con todo (`repos` vacío o con `*`);
- dos tokens con el mismo patrón exacto o glob.

Los empates entre globs distintos con los mismos literales que casen con un
mismo repo (p. ej. `a*` y `*b` sobre `ab`) no se enumeran estáticamente, pero el
helper los rechaza como ambiguos en el momento de la petición. `doctor` también
valida la config completa al cargarla.

## Notas prácticas

- Los tokens son fine-grained PATs creados por la misma cuenta u otra: GitHub
  autentica por token, no por el `username` que envía git (`x-access-token` por
  defecto, configurable con `--username`).
- Conviene que los patrones de `gittok` reflejen los repositorios a los que ese
  PAT tiene permiso en GitHub; GitHub sigue siendo quien aplica los permisos
  reales.
- Un patrón de repositorio no restringe lecturas públicas anónimas: si una org
  no está configurada, git no recibe credenciales, pero un repo público puede
  seguir clonándose sin autenticación.
