[English](LOGS.md) · [Deutsch](LOGS_de.md) · [Polski](LOGS_pl.md) · **Español**

# Registros e informes de fallos

Volver al [README completo](README-full_es.md#registros-e-informes-de-fallos).

## Dónde

| | |
|---|---|
| Linux | `~/.local/state/axross-files-matrix/logs/` (`$XDG_STATE_HOME/axross-files-matrix/logs/` cuando está definida) |
| macOS | `~/Library/Logs/axross-files-matrix/` |
| Windows | `%LOCALAPPDATA%\axross-files-matrix\logs\` |

- `axross-files-matrix.log` - lo que hace el programa; `--debug` escribe más, también en el terminal (y
  mantiene el inicio allí, como hace `--foreground`; igual `--frame-stats` y `--debug-lod`).
  Cinco archivos de como máximo 5 MB (`axross-files-matrix.log.1` … `.4`). `--vr` también lo escribe.
- `crash.log` - una línea por cada inicio (versión, id de proceso, hora, plataforma), cada pánico con
  su lugar y pila, y los volcados de hilos de abajo. Pasa a `crash.log.1` a 1 MB.
- Legible solo por ti (0600). Ningún contenido de archivos, texto escrito, mensajes ni contraseñas: nombres
  de hilos, los nombres de paso propios del programa y direcciones de código; la carpeta personal se escribe como `~`.
- `~/.cache/axross-files-matrix/detached.log` (macOS `~/Library/Caches/axross-files-matrix/detached.log`) es otro
  archivo: lo que dijo un inicio desde un terminal mientras pasaba a segundo plano.

## ¿La ventana se cuelga?

Escribe todos los hilos en `crash.log`; el programa sigue:

```sh
kill -USR1 <pid>        # Linux, macOS; pgrep -f axross-files-matrix lists the pids
```

- El hilo de la ventana viene con su pila; los demás hilos del programa con sus nombres, sus
  pasos (`phases:`) y lo que según el sistema esperan; los hilos de bibliotecas igual.
- Solo se interrumpe el hilo de la ventana para obtener su pila, así que no se perturba el trabajo de
  ningún otro hilo (macOS: la pila de cada hilo, leída mientras se retiene un momento).
- **Windows**, en PowerShell - la línea de la línea de inicio de crash.log de esa ejecución (cada hilo por
  nombre, sin pilas):

  ```powershell
  [System.Threading.EventWaitHandle]::OpenExisting('Local\axross-files-matrix-diag-<pid>').Set()
  ```

## El perro guardián

- Cuando la ventana deja de responder - un fotograma que no termina en 5 segundos o, tras 5 segundos
  tranquilos, un fotograma pedido que no llega en otros 5 - el programa escribe por sí mismo un volcado así
  y un aviso en el registro; una vez por cuelgue.
- `AXROSS_DIAG_STALL_SECS=N` cambia los 5 segundos (`0`: desactivado).
- Su coste en reposo es casi nulo: a una ventana que no tiene nada que dibujar (la lluvia apagada o
  *Reducir el movimiento*, nadie en las teclas) se le pide un fotograma a los 5 s, luego a los 10, 20, 40 y
  a partir de entonces cada 60 s; volver a usar la ventana lo devuelve a 5 s.
- Un cuelgue se detecta igual de rápido que antes: dentro de un fotograma siempre a los 5 s; entre dos
  fotogramas de una ventana en reposo, Linux (x86_64, aarch64) ve al instante que el hilo de la ventana
  ya no espera eventos y pregunta justo entonces. En macOS y Windows - y para un cuelgue dentro
  de la propia espera de eventos - una ventana en reposo lo comunica con el siguiente fotograma pedido, como
  máximo 65 s después; `kill -USR1` (arriba) escribe el volcado en cualquier momento.
- Un programa detenido (Ctrl+Z, un depurador) no se toma por colgado; la vigilancia termina cuando la ventana
  se cierra.

## Leer una pila

- Los programas de las versiones no llevan nombres de símbolos, así que una pila muestra `axross-files-matrix+0x1a2b3c`.
- Esos desplazamientos coinciden con una compilación de la misma versión con `CARGO_PROFILE_RELEASE_STRIP=false`;
  `addr2line -f -C -e <that build> 0x1a2b3c` (Linux) o `atos` (macOS) nombra las funciones.
- Los nombres de paso (`phases: frame > ui > …`) suelen decir bastante sin eso.
- Adjunta `crash.log` a un informe de error sobre un cuelgue o un fallo.

El módulo es el mismo en cada herramienta Rust de axross (axross-shared `diag/diag.rs`, mantenido byte a byte
por `kit.lock`).
