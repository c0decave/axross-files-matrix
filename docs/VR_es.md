[English](VR.md) · [Deutsch](VR_de.md) · [Polski](VR_pl.md) · **Español**

# VR

Volver al [README completo](README-full_es.md#vr). Guía en alemán:
[VR-LINUX.de.md](VR-LINUX.de.md).

*Una vista previa desde 0.2.0, solo Linux.* `axross-files-matrix --vr` muestra el
programa en un visor mediante el runtime OpenXR del escritorio - OpenXR puro de
Khronos, sin SDK de fabricante, sin motor.

- **Cómo conseguirlo**: el archivo `...-linux-x86_64-vr.tar.gz` de la versión (los demás archivos
  no tienen VR; el actualizador descarga la compilación de la ventana), o compila con la
  característica `vr` (desactivada por defecto).
- **Estado: aún no se ha ejecutado en un visor real.** Probado sin cabeza y en el visor
  simulado de Monado en la CI, en un renderizador por software (lavapipe). Los visores,
  runtimes y mandos de abajo son aquello para lo que está escrito, no probados.
  Windows sin probar; macOS no tiene runtime.
- **Antes de ponértelo**:
  - epilepsia o malestar - quítatelo (el guardián de destellos no es una promesa para
    cada ojo y cada visor);
  - mareo por movimiento: empieza sentado, con teletransportes y giros por pasos (los
    predeterminados), para en la primera molestia;
  - despeja la zona de juego y configura el límite del runtime.

```sh
cargo build --release --features vr
axross-files-matrix --vr                # what the window shows
axross-files-matrix --vr ~/src          # these folders alone
axross-files-matrix --vr --demo         # a made-up city: nothing of this machine's read
axross-files-matrix --vr --seated       # a standing player's height, seated
axross-files-matrix --vr --axross       # axross's remote systems too (kept once asked)
axross-files-matrix --vr --full-detail  # the runtime's full picture size, 4 samples a pixel
```

## El panel

El visor maneja el núcleo de la ventana y tiene lo que tiene la ventana: cada
isla, la caché de recorridos, la búsqueda, el inspector, el visor, el Teletransporte, Fuentes,
Ajustes, la leyenda, los lugares guardados. El panel (botón de menú izquierdo) tiene estas pestañas,
que se manejan con el gatillo:

| Pestaña | Qué hace (la tecla de la ventana) |
|---|---|
| Islas | cada isla: Ir (vista entera), Encuadrar (Z); Inicio; el mundo desde arriba |
| Teletransporte | el menú Teletransporte (T), filtro escrito en el teclado del panel; lugares (1..9, Ctrl+1..9) compartidos con la ventana - uno dentro de un sistema remoto lo abre |
| Fuentes | lista, añadir una carpeta (escrita en el teclado del panel), quitar, parar, recorrer de nuevo |
| Inspector | Teletransportar aquí, Ver la isla, Ver aquí; Abrir, Mostrar en el gestor de archivos, Abrir en axross - **en el escritorio del PC**, con las preguntas de la ventana primero |
| Búsqueda | nombres y términos de acceso (`is:setuid`, `is:world-writable`, `owner:root`, ...); resultado siguiente y anterior (N) |
| Visor | el visor de la ventana |
| Mapa | el mundo desde arriba; el gatillo sobre él teletransporta allí |
| Leyenda | la leyenda de colores (L); sus filas cambian alturas (B) y colores (P) y buscan términos de acceso |
| Ajustes | los ajustes de la ventana, compartidos (alturas, colores, lluvia, resplandor, tamaños, sistemas de archivos pseudo, reducir el movimiento, ...) |
| Comodidad | movimiento suave, viñeta, parpadeo, sentado o de pie, el panel me sigue, diseño, detalle bajo, nombres anónimos, sistemas remotos de axross, Salir de VR (se pregunta una vez más; termina el programa) |

**En VR**: lo que señala el puntero se dice al pie del panel (sin etiquetas
sobre la ciudad); sin líneas de escaneo; el visor fija la tasa de fotogramas; Reducir
el movimiento desactiva el movimiento suave; la comprobación de actualizaciones sigue siendo la de la ventana.

## Runtimes y mandos

- **Runtimes de Linux**: Monado (Index, Vive, WMR y otros), WiVRn (Quest,
  Pico, en streaming), SteamVR; un Quest también mediante Steam Link o ALVR.
- **Windows** (SteamVR, Virtual Desktop, Horizon Link) sin probar - la característica
  `vr` se compila solo para Linux.
- Necesita Vulkan (`XR_KHR_vulkan_enable2`); pide OpenXR 1.1, acepta 1.0.
- **Mandos**: el mando simple de Khronos en todas partes; asignaciones propias para
  Index, Touch (Quest 2/3/3S/Pro), Pico 4 / Neo 3, WMR / HP Reverb G2, Vive
  wand (perfiles de fabricante solo donde el runtime tiene la extensión).

| Acción | Control |
|---|---|
| Señalar y elegir | gatillo |
| Apuntar un teletransporte | stick derecho hacia delante (suéltalo: allí) |
| Giro por pasos de 45° | izquierda/derecha en el stick |
| Panel | el botón de menú izquierdo (Index: B izquierdo) |
| Teletransporte adonde señala la mano derecha | A a la derecha (Index, Touch, Pico, HP), clic del trackpad derecho (WMR), botón de menú derecho (Vive wand, mando simple - que no tiene stick: giros por pasos desde el panel) |

## Comodidad y detalle

- Teletransporte y giros por pasos por defecto; vuelo suave y giros suaves en el panel,
  con una viñeta.
- Sentado eleva la cabeza 0,45 m (se conserva entre teletransportes; un runtime sin
  suelo pone la cabeza a 1,6 m y sentado no eleva nada).
- El panel se queda donde está; «El panel me sigue» lo hace deslizarse de vuelta, «Traer el
  panel aquí» una vez.
- Como máximo dos cortes por segundo para teletransportes, giros por pasos e Ir; como máximo dos por
  segundo para cambios de alturas, colores o diseño (cuatro juntos, medidos
  dentro de la regla). Los pilares de la búsqueda cambian como máximo dos veces por segundo. Sin warp
  en VR.
- **Detalle**: detalle bajo por defecto (una muestra por píxel, sombreado más barato,
  imágenes de los ojos una quinta parte más pequeñas en cada dirección que las recomendadas); `--full-detail`
  o la pestaña Comodidad para el completo.

## Seguridad frente a destellos en VR

- **Diseños**: Matrix, Datastream, Lightgrid (pestaña Comodidad, compartida), cada uno
  medido a 72, 90 y 120 Hz, guardián apagado y encendido, detalle completo y bajo; el
  propio guardián comprobado a 72, 80, 90, 120, 144 Hz; diseños no medidos a 80
  o 144 Hz ([FLASH_SAFETY_es.md](FLASH_SAFETY_es.md#en-vr), «No se afirma en VR»).
- **El impulso del vuelo suave necesita la viñeta**: sin ella el vuelo se queda en
  12 m/s; con impulso (48 m/s) los bordes de la vista cumplen la regla de destellos solo
  con viñeta.
- **Sin Movimiento intenso en VR**: en la vista de un visor destella más allá de la regla.
- **El guardián** mide ambos ojos en campos de 10 grados de los ángulos de la cabeza,
  coloca el mismo velo en ambos, distingue un giro de la cabeza por su pose; todo lo
  mostrado, también los paneles, se mide ([FLASH_SAFETY_es.md](FLASH_SAFETY_es.md#en-vr)).

## Privacidad en VR

Lo que este programa garantiza, en VR igual que en la ventana:

- **Los archivos se quedan en este equipo - salvo que pidas axross.**
  - Por defecto `--vr` lee solo carpetas y montajes locales: ningún servidor MCP
    (el de la demo nunca), ninguna comprobación de actualizaciones, ningún socket propio (las pruebas leen
    las fuentes de VR y ejecutan el núcleo como un visor para comprobarlo).
  - Un montaje que está él mismo en una red (NFS, SMB, sshfs) es una isla como
    cualquier otra - su tráfico es el de ese sistema de archivos; Fuentes lo quita.
- **Los sistemas remotos de axross, bajo petición**: «Sistemas remotos de axross» en la pestaña
  Comodidad (o `--vr --axross`) permite a VR usar el servidor MCP local de axross;
  se conserva una vez pedido y se desactiva desde el mismo sitio. La comprobación de actualizaciones queda
  fuera de VR en ambos casos.
- **El runtime recibe las imágenes de los ojos y nada más**; el teclado del panel
  es del propio programa (nada de lo escrito va al software del visor).
- **Apertura en el PC**: Abrir, Mostrar en el gestor de archivos y Abrir en axross inician
  un programa en el escritorio del PC, nunca en el visor, con las preguntas de la ventana primero.
- **Ningún crate de telemetría**, con ninguna característica ni plataforma: `Cargo.lock` se contrasta en la CI con una
  lista de denegación (`security/telemetry-denylist.txt`,
  `scripts/no_telemetry.py`), además de la revisión de la cadena de suministro de cada
  crate.
- **Ningún SDK de fabricante**: solo el cargador OpenXR de Khronos (encontrado en tiempo de ejecución) y
  los bindings `openxr`; extensiones de fabricante solo donde se ofrecen, solo para
  mandos.
- **Nombres anónimos** (pestaña Comodidad) para retransmitir y grabar; el visor
  entonces no muestra contenido.

Lo que no puede cambiar - el visor y el runtime ven lo que muestran:

| Visor / runtime | Qué ve o envía |
|---|---|
| **Meta Quest** | Horizon OS necesita una cuenta Meta y envía siempre datos «esenciales» (estado del dispositivo y de las apps, rendimiento - incluido el nombre de la app en ejecución, o el del cliente de streaming con WiVRn o Steam Link); los registros de fallos pueden contener poses de manos y cuerpo; las capturas, la retransmisión y Meta AI ven la pantalla |
| **Horizon Link** en el PC | una cuenta Meta allí; el runtime cerrado de Meta recibe las imágenes |
| **Pico** | necesita una cuenta de ByteDance |
| **SteamVR** | viene con la recopilación de datos de Steam |
| **Monado** con un visor por cable | no envía nada |

- Lo más privado: WiVRn desde Linux, luego Steam Link o ALVR (la cuenta de Valve
  y la política de datos de SteamVR).
- Un cliente de streaming o un visor decide qué ocurre con el vídeo que recibe -
  y las imágenes muestran los nombres de tus archivos.
