[English](README-full.md) · [Deutsch](README-full_de.md) · [Polski](README-full_pl.md) · **Español**

# axross-files-matrix - el README completo

Los datos de tus puntos de montaje como una ciudad 3D por la que vuelas, con acceso real a los archivos.
Rust (wgpu y egui), un compañero de [axross](https://github.com/c0decave/axross). El README corto
con el inicio rápido: [README_es](../README_es.md). Esta página es la vista general; los archivos temáticos
de las secciones enlazadas (en inglés) contienen cada detalle.

> **Aviso de fotosensibilidad.** La ciudad se mueve: lluvia digital, vuelos, el warp del teletransporte.
> La imagen está protegida contra destellos (WCAG 2.3.1 y 2.3.2: como máximo tres destellos por segundo,
> sin destellos en rojo saturado), pero no se garantiza que sea segura para todos, y el *Movimiento
> intenso* (desactivado hasta que confirmes su aviso) queda fuera de esa garantía. *Ajustes › Reducir el
> movimiento* detiene la lluvia y el warp. Si tú o quien esté mirando tiene epilepsia o se encuentra mal, detente.
> Detalles: [FLASH_SAFETY_es.md](FLASH_SAFETY_es.md).

## Idioma

- El idioma es el del sistema si es alemán, inglés, polaco o español; si no, **alemán**.
- Se cambia, por este orden, con `--lang de|en|pl|es`, la variable de entorno `AXROSS_LANG` o *Ajustes › Idioma* (surte efecto al instante).
- Están traducidos la ventana, `--help` y los mensajes de la línea de comandos; los nombres de archivo se dejan como son. Los archivos de registro están en inglés.

## De un vistazo

- **Cada montaje una isla**: discos locales, montajes, `/dev`, `/proc`, `/sys` y los sistemas remotos de axross.
- **Edificios** coloreados por tipo, brillantes si cambiaron hace poco; los distritos lejanos se vuelven bloques.
- **Tres diseños** (Matrix, Datastream, Lightgrid), intercambiables en vivo, cada uno dentro de la regla de destellos.
- **Solo lectura**: no cambia nada en ningún disco. Sin telemetría.

## Instalar

- Linux (AppImage, tar.gz, una compilación con VR), macOS (dmg universal), Windows (zip) desde las
  [versiones](https://github.com/c0decave/axross-files-matrix/releases) o `cargo install axross-files-matrix`.
- Cada archivo está en el `SHA256SUMS` firmado por el mantenedor.
- Necesita una GPU accesible mediante Vulkan, Metal, DirectX 12 u OpenGL.
- macOS no está notarizado: *Abrir igualmente* una vez.
- Una comprobación de actualizaciones al día en GitHub, solo si lo permites; *Ajustes › Actualizaciones*: preguntar siempre, permitir siempre o nunca.

Todos los archivos, los pasos de macOS y la comprobación de actualizaciones: [INSTALL_es.md](INSTALL_es.md).

## Uso

```sh
axross-files-matrix                      # cada montaje, los backends de axross, el equipo
axross-files-matrix ~/projects /srv      # solo las islas de estas carpetas
axross-files-matrix --demo               # una ciudad inventada
```

- `--help` lista cada opción; desde un terminal el programa pasa a segundo plano (`-F` lo mantiene allí).
- **Fuentes** (el botón de la barra) lista las islas; añadir o quitar carpetas, detener un recorrido o repetirlo.
- Cada opción, `--dump-city`, `--synthetic` y las fuentes: [SETTINGS_es.md](SETTINGS_es.md).

### Controles

- **Volar**: W A S D, Q / E girar, Espacio / C subir y bajar, Mayús más rápido, arrastrar con el botón derecho mira alrededor; F cambia a órbita y mapa.
- **Buscar**: el clic elige, / busca (N siguiente resultado), T teletransporta, 1 - 9 lugares guardados, Inicio vuelve.
- **Aspecto**: B alturas, P colores de acceso, L leyenda, V muestra un archivo, F9 modo anónimo.
- **Abrir**: O en axross, Mayús+O con el programa predeterminado.
- **Ayuda**: H o F1; Ctrl+Q (⌘Q) sale.

Cada tecla y las reglas de salida: [KEYS_es.md](KEYS_es.md).

## Lo que ves

- **Islas**: el equipo en el centro, los montajes locales alrededor, los backends remotos de axross más lejos; haces de cada disco a sus islas.
- **Alturas** (B): horizonte, logarítmica o tamaño real (10 GB se alza 1000 veces más que 10 MB).
- **Colores** (P): por tipo o por acceso: de quién, qué puedes hacer, set-id y escribible por cualquiera en ámbar; palabras de búsqueda como `is:setuid`, `owner:root`.
- **Los árboles propios del sistema**: `/dev`, `/proc` (procesos por memoria) y `/sys`: listados, nunca abiertos ni escritos.

Colores, diseños, alturas, acceso y palabras de búsqueda: [CITY_es.md](CITY_es.md).

## Otros sistemas y abrir

- **Teletransporte (T)** lista cada conexión guardada en axross y conecta mediante el servidor MCP de axross, solo lectura.
- **No se pide ni se guarda ninguna contraseña**: un sistema bloqueado abre el gestor de conexiones de axross.
- **Abrir** (O en axross, Mayús+O el programa predeterminado) abre al instante los archivos corrientes y **pregunta antes** con programas, enlaces, dispositivos, nombres falsos, medios extraíbles o de red y tipos desconocidos.

Detalles: [SYSTEMS_es.md](SYSTEMS_es.md).

### Con axross

[axross](https://github.com/c0decave/axross) es el gestor de archivos al que pertenece esta ciudad. Con **axross 0.15.186 o posterior**:

- sus sistemas remotos son islas (mediante su servidor MCP);
- *Abrir en axross* (O) abre en él un archivo o una carpeta;
- un sistema que necesita contraseña se desbloquea en su gestor de conexiones.

## El visor

- **V** abre el archivo elegido en la ciudad: un panel junto a su edificio.
- Imágenes, texto y código, texto PDF, datos de sonido y vídeo, archivos comprimidos, tablas SQLite, hexadecimal: por contenido, no por nombre.
- Lee del disco o de cualquier backend de axross; no se ejecuta ni se escribe nada.
- Los **archivos hostiles** se mantienen dentro de presupuestos (tiempo, memoria, tamaños); en Linux, en un proceso propio y limitado.
- Desactivado en modo anónimo; los archivos ilegibles (según la vista de acceso) no se muestran.

## La demo

- `--demo` (o *Iniciar la demo* en Fuentes) vuela por una ciudad, un equipo y unos sistemas inventados, con un recorrido guiado con subtítulos.
- No se lee nada de los discos ni del equipo; no se inicia ningún servidor MCP; sus ajustes se quedan en memoria.

### Modo anónimo

- `--anonymous` o F9: cada nombre inventado (*replace*) o una palabra por elemento (*hide*), para capturas de pantalla y grabaciones.
- La búsqueda, la vista previa, el visor y Abrir están desactivados mientras está activo.
- Una forma de mostrar, no un cifrado: la caché y los ajustes conservan los nombres reales.

## Ajustes

- Guardados en `settings.json` (en Linux `~/.config/axross-files-matrix/`); la caché de recorridos en `~/.cache/axross-files-matrix/`.
- Grupos: idioma, acceso, islas, ciudad, axross, caché de recorridos, aspecto, vuelo, actualizaciones.
- El **Movimiento intenso** (desactivado por defecto) queda fuera de la garantía de destellos y pregunta antes; *Reducir el movimiento* tiene prioridad.

Cada ajuste: [SETTINGS_es.md](SETTINGS_es.md#ajustes).

## VR

*Una vista previa desde 0.2.0, solo Linux.* `axross-files-matrix --vr` (una compilación con `vr`) muestra el programa en un visor mediante OpenXR.

- **Aún no se ha ejecutado en un visor real**: probado sin ventana y en uno simulado.
- **Antes de ponértelo**: quítatelo si te encuentras mal; empieza sentado, con teletransporte y giros por pasos; despeja el área de juego.
- El visor tiene lo que tiene la ventana, en un panel de pestañas (botón de menú izquierdo).
- Monado, WiVRn, SteamVR; mandos Index, Touch, Pico, WMR, Vive.
- Sin Movimiento intenso en VR; el guardián de destellos mide ambos ojos.

Comandos, panel, mandos, comodidad: [VR_es.md](VR_es.md); guía en alemán: [VR-LINUX.de.md](VR-LINUX.de.md).

### Privacidad en VR

- Por defecto solo carpetas locales: sin servidor MCP, sin comprobación de actualizaciones, sin socket.
- Los sistemas remotos de axross solo si lo pides (`--vr --axross`).
- El entorno de ejecución recibe las imágenes de los ojos y nada más; sin crate de telemetría, sin SDK del fabricante.

## GPU

- Dibuja wgpu: Vulkan, Metal, DirectX 12 u OpenGL; se prefiere la GPU dedicada (*Ajustes › GPU*).
- Portátiles con dos GPU: pide por sí mismo la GPU dedicada (PRIME, `DRI_PRIME`).
- `WGPU_BACKEND`, `WGPU_ADAPTER_NAME`, `WGPU_POWER_PREF` cambian la elección.
- `--adapters` dice lo que encuentra; `--benchmark` mide tiempos de fotograma. Detalles: [GPU_es.md](GPU_es.md).

## Solución de problemas

- **Sin ventana, o lenta**: pega `axross-files-matrix --adapters` en el informe de error.
- **Parpadea**: ejecuta con `--debug-lod` y envía 10 s de su salida.
- **La imagen se atenúa un momento**: el guardián de destellos suavizó una parte que iba a destellar.
- **La ventana se cuelga**: `kill -USR1 <pid>` escribe cada hilo en `crash.log`; adjúntalo.

## Registros e informes de fallos

- **Registro**: `axross-files-matrix.log` en `~/.local/state/axross-files-matrix/logs/` (macOS `~/Library/Logs/axross-files-matrix/`, Windows `%LOCALAPPDATA%\axross-files-matrix\logs\`); `--debug` escribe más, también en el terminal. Los archivos de registro están en inglés.
- **crash.log** a su lado: cada inicio, cada pánico con su pila.
- **Un cuelgue**: `kill -USR1 <pid>` escribe allí cada hilo y la ventana sigue; el vigilante de la ventana escribe por sí mismo un volcado tras 5 s sin respuesta.
- Privado (0600), sin contenido de archivos ni texto escrito. Detalles: [LOGS_es.md](LOGS_es.md).

## Compilar

```sh
cargo build --release
cargo build --release --features vr                 # con VR (Linux)
cargo test
```

- Rust 1.95 o posterior; Linux solo necesita un compilador de C.
- Pruebas de rendimiento y de capturas: [BUILDING.md](BUILDING.md); [PERFORMANCE.md](PERFORMANCE.md); versiones: [RELEASING.md](RELEASING.md).

## Capturas de pantalla

<table>
  <tr>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/city-200k.png" alt="A city of 200 000 files as the window first shows it"></td>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/street.png" alt="Among the towers"></td>
  </tr>
  <tr>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/city-small.png" alt="A small city beside the machine's island"></td>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/hardware.png" alt="The machine's island: cores, memory, cards, disks"></td>
  </tr>
  <tr>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/search.png" alt="Search hits as pillars of light"></td>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/preview.png" alt="The inspect panel with a preview"></td>
  </tr>
  <tr>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/teleport.png" alt="The teleport menu"></td>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/teleport-systems.png" alt="The teleport menu with the systems of axross's connection manager"></td>
  </tr>
  <tr>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/design-datastream.png" alt="The Datastream design: towers of glowing text in deep blue space"></td>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/design-lightgrid.png" alt="The Lightgrid design: edge-lit blocks on a glossy neon grid"></td>
  </tr>
  <tr>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/design-datastream-street.png" alt="Datastream among the towers: their lines of text near by"></td>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/design-lightgrid-street.png" alt="Lightgrid among the blocks: their traced lines and roof rims"></td>
  </tr>
  <tr>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/viewer.png" alt="The viewer: a PDF's pages beside its building"></td>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/demo.png" alt="The demo: a made-up home folder, NAS, cloud bucket and computer seen from above"></td>
  </tr>
</table>

<table>
  <tr>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/screenshots/main-es.png" alt="Ventana principal"></td>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/screenshots/settings-es.png" alt="Ajustes"></td>
  </tr>
</table>


Árboles inventados (`--synthetic`) en un equipo inventado, renderizados por las pruebas ([BUILDING.md](BUILDING.md#screenshots)). La ventana principal y los ajustes en cada idioma están en `docs/screenshots/`.

## Licencia

Apache-2.0 ([LICENSE](../LICENSE)); de qué está hecho: [THIRD_PARTY_LICENSES.md](../THIRD_PARTY_LICENSES.md).
