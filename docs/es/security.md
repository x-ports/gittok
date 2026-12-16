# Seguridad

## Activos y objetivo

- **Tokens**: fine-grained PATs (uno o varios por org y máquina).
- **Config**: metadatos de tokens y reglas de enrutado (sin secretos).
- **Credenciales que ve git**: solo deben entregarse al host/org/repo correcto,
  por HTTPS y si el token está habilitado, vigente y sin ambigüedad.

El objetivo es controlar qué credenciales existen y se usan en cada máquina,
reducir el alcance de un token filtrado y evitar fallos silenciosos que acaben
dando un token más amplio del previsto.

## Almacenamiento de secretos

- **Backend por defecto: keyring del SO** (macOS Keychain, Windows Credential
  Manager, Secret Service en Linux), servicio `gittok`, cuenta
  `host/org/nombre`. `--backend auto` prueba el keyring con un roundtrip y cae a
  fichero cifrado solo si no está disponible (avisando por stderr).
- **Backend `file`**: cada secreto se cifra con age usando una identidad híbrida
  post-cuántica (`age::pq`, ML-KEM768+X25519) y se guarda en
  `~/.local/share/gittok/secrets/<clave>.age` con permisos `0600`. La identidad
  vive en `~/.local/share/gittok/identity.txt` con `0600`; los directorios son
  `0700`.
- La config (`~/.config/gittok/config.toml`) nunca contiene secretos y también
  se escribe con `0600`.
- Las claves de secreto incluyen `host/org/nombre`; para ficheros se codifican
  sin colisiones (`/` -> `%2F`, `:` -> `%3A`, etc.).

## Manejo de secretos

- El token nunca se pasa por argumentos de línea de comandos (no aparece en
  `ps`): se lee por stdin o con prompt oculto (`rpassword`).
- Los buffers con tokens se envuelven en `Zeroizing` para borrarlos al salir.
- El token nunca se imprime, ni en `token list` (tabla o `--json`), ni en
  `doctor`, ni en mensajes de error. Las salidas de metadatos solo muestran
  nombre, host, org, repos, usuario, backend, estado y caducidad.
- `git-credential store` y `erase` consumen la entrada y no persisten nada: git
  no puede sobrescribir el almacén de gittok.
- `setup-git` hace backup de helpers previos en
  `~/.config/gittok/git-helper-backup.txt` (`0600`). Ese fichero copia la
  configuración de helpers reemplazada (comandos, no tokens de gittok); si un
  helper antiguo llevaba un secreto incrustado, el backup queda también `0600`.

## Política fail-closed

- Solo `https`: cualquier otro protocolo se rechaza.
- Validación estricta de host, org, repo, nombre de token, patrones y usuario;
  se normaliza a minúsculas y se rechazan rutas con segmentos extra.
- Gana la regla más específica; una ambigüedad (empate de especificidad) no
  devuelve credenciales.
- Un token específico deshabilitado, caducado o sin secreto bloquea ese repo:
  no se cae a un token más genérico.
- La fecha `--expires` es control local: al pasarla, el helper deja de usar el
  token aunque GitHub aún lo acepte. `doctor` falla si un token habilitado está
  caducado.
- Token desconocido para la org/repo -> sin salida ni mensaje (no se revela
  configuración); token deshabilitado/caducado/ambiguo/sin secreto -> mensaje
  explicativo por stderr y ninguna credencial por stdout.
- Config inválida o inaccesible -> error; el helper no entrega nada.

## Integración con git

`gittok setup-git`:

1. Lee los helpers globales (`credential.helper`) y los helpers con ámbito URL
   de cada host gestionado (`credential.https://<host>.helper`), que es donde
   herramientas como `gh` suelen configurarse.
2. Hace backup de lo que reemplaza (si no era ya de gittok).
3. Borra ambos tipos de helper y deja, en este orden, un reset vacío y el
   helper `!<'ruta absoluta de gittok'> git-credential`.
4. Activa `credential.https://<host>.useHttpPath = true` para que el helper vea
   `org/repo.git`.

Así, para una org no gestionada no queda ningún helper posterior que pueda
surtir credenciales. `doctor` verifica:

- que el helper de este ejecutable está configurado y precedido por el reset;
- que no hay helpers no vacíos después de gittok;
- que no quedan helpers con ámbito URL para los hosts gestionados;
- que `useHttpPath` está activo;
- que cada token tiene secreto legible y fecha válida, y que no hay conflictos
  estáticos de patrones.

Recomendaciones: usar remotos HTTPS (SSH no pasa por el helper) y
`GIT_TERMINAL_PROMPT=0` en scripts/CI para que un fallo de credenciales no quede
esperando entrada interactiva.

## Rotación y revocación

- Un PAT por máquina y org (o por máquina, org y propósito): si se filtra o se
  pierde un equipo, se revoca en GitHub solo ese token.
- Rotar en local: `gittok token add <org> --name <n> --force` (mantiene el
  estado habilitado/deshabilitado y sustituye patrones, caducidad y secreto; con
  rollback si falla el guardado de config).
- Cortar acceso en una máquina sin borrar el token: `gittok deny <org> --name <n>`
  (reversible con `allow`).
- Borrar definitivamente: `gittok token remove <org> --name <n>` (borra secreto
  y config; si el backend es `file`, el fichero `.age` desaparece).
- Si se pierde `identity.txt` del backend `file`, los secretos cifrados no se
  pueden descifrar: hay que borrar/re-añadir los tokens en esa máquina.

## Limitaciones conocidas

- Es un control local: un usuario con shell en la máquina puede leer el keyring,
  ejecutar `gittok token list` (metadatos) o usar git con los tokens
  configurados. No protege frente a code execution malicioso en la misma cuenta.
- En el backend `file`, la identidad age está en la misma máquina que los
  cifrados: protege copias/backups accidentales y lectura del fichero de
  secretos, no un compromiso completo del usuario local.
- Git puede tener configuración local de repositorio (`credential.helper` en
  `.git/config`) que añada helpers; `doctor` solo inspecciona la config global.
- GitHub aplica los permisos reales del PAT (repositorios y permisos
  seleccionados, políticas/approval de la org, SSO si aplica); `gittok` decide
  qué token entrega, no concede permisos.
- Los tokens en memoria pueden existir brevemente en el proceso del helper y en
  git; se minimiza con `Zeroizing` y sin volcarlos a disco ni a logs.
