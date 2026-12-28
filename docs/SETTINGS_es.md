[English](SETTINGS.md) · [Deutsch](SETTINGS_de.md) · [Polski](SETTINGS_pl.md) · **Español**

# Opciones y ajustes

Volver al [README completo](README-full_es.md#ajustes).

## Línea de comandos

```sh
axross-files-matrix                      # every mountpoint, axross's backends, the machine
axross-files-matrix ~/projects /srv      # islands of these folders only
axross-files-matrix -- -odd-name         # after `--` every argument is a folder
axross-files-matrix --demo               # a made-up town (see DEMO.md)
axross-files-matrix --synthetic 200000   # a made-up city, to look at or measure
axross-files-matrix --dump-city DIR --json   # the city as JSON, no window
axross-files-matrix --adapters           # every GPU adapter and the one used
axross-files-matrix --benchmark          # frame times on this machine (see GPU.md)
```

- `--help` enumera todas las opciones.
- Iniciado desde un terminal, pasa a segundo plano (`--foreground` o `-F`
  lo mantiene en primer plano, y también `--debug`, `--frame-stats` y `--debug-lod`, que escriben allí);
  lo que dice mientras tanto va a `~/.cache/axross-files-matrix/detached.log` (macOS
  `~/Library/Caches/axross-files-matrix/detached.log`). El registro propio del programa:
  [LOGS_es.md](LOGS_es.md).
- Una opción desconocida es un error, con la que probablemente se quería.

| Opción | |
|---|---|
| `--synthetic N` | una ciudad inventada de N archivos |
| `--demo`, `--demo-scale F` | la ciudad de la demo, F veces más grande |
| `--anonymous[=hide\|replace]` | cada nombre inventado (predeterminado) u oculto |
| `--no-mcp` | no buscar el servidor MCP de axross |
| `--no-hardware` | sin isla del equipo |
| `--no-cache` | ni leer ni escribir la caché de recorridos |
| `--frame-stats` | tiempos de fotograma a stderr, como máximo una vez por segundo |
| `--fixed-lod`, `--debug-lod` | sin nivel de detalle adaptativo; su estado sobre la vista y en stderr |
| `--dump-city DIR [--json] [--depth N] [--anonymous]` | recorrer, disponer e imprimir la ciudad (profundidad 3 por defecto); sin ventana |
| `--benchmark ...` | véase [GPU_es.md](GPU_es.md#benchmark) |
| `--self-test`, `--version`, `--adapters` | comprobaciones e informes |
| `--vr ...` | véase [VR_es.md](VR_es.md) |

## Fuentes

**Fuentes** (el botón de la barra) lista las islas y lo que encontraron sus recorridos.

- Añade una carpeta por su ruta (`~` es el directorio personal): recorrida al instante, una isla en cada
  inicio hasta *quitar*.
- Una isla por carpeta: la misma carpeta otra vez (a través de un enlace o `..`), una
  dentro de una isla o una que contenga una isla se rechaza, con el motivo.
- *parar* termina un recorrido (lo que encontró se queda); *recorrer de nuevo* lo lee otra vez.

## Ajustes

- Guardados en `settings.json` en la carpeta de configuración
  (`~/.config/axross-files-matrix/` en Linux).
- Un archivo que no se puede leer se aparta, no es fatal.
- La caché de recorridos está en `~/.cache/axross-files-matrix/` (solo tú puedes leerla).

| Grupo | Ajustes |
|---|---|
| Acceso | solo lectura (el único modo en esta versión), la pregunta antes del vuelo |
| Islas | sistemas de archivos pseudo, montajes bind, la isla del equipo, los árboles propios del sistema, tamaños según el espacio en disco o por longitud |
| Ciudad | alturas (horizonte, logarítmica, tamaño real; una escala para la ciudad), colores (por tipo, por acceso) |
| axross | el servidor MCP y su comando |
| Caché de recorridos | tamaño y antigüedad, si se guardan los medios extraíbles y las islas de red y remotas, *Vaciar la caché* |
| Aspecto | diseño (Matrix, Datastream, Lightgrid), etiquetas, cielo en movimiento, resplandor, líneas de escaneo, bordes suaves, detalle bajo, fotogramas por segundo cuando nada se mueve, reducir el movimiento, movimiento intenso |
| Otros | GPU, apertura, anónimo desde el inicio, ratón, actualizaciones |

## Movimiento intenso

Desactivado por defecto.

- Conserva el destello completo en vuelo - ventanas iluminadas, bordes resplandecientes, nombres -
  sin mezcla de movimiento, con el giro más rápido (80°/s) y un zoom por muescas.
- Puede destellar con el movimiento rápido a altas tasas de refresco, así que se activa solo tras un
  aviso de fotosensibilidad confirmado.
- El guardián de destellos sigue activo, pero el movimiento intenso queda fuera de la
  garantía medida ([FLASH_SAFETY_es.md](FLASH_SAFETY_es.md#movimiento-intenso-fuera-de-la-garantía)).
- Reducir el movimiento lo anula; el modo anónimo lo deja como está; la demo
  lo tiene desactivado; una insignia *INTENSO* en la barra lo desactiva con un clic.
