[English](TROUBLESHOOTING.md) · [Deutsch](TROUBLESHOOTING_de.md) · [Polski](TROUBLESHOOTING_pl.md) · **Español**

# Solución de problemas

Volver al [README completo](README-full_es.md#solución-de-problemas).

## La ventana se cuelga

`kill -USR1 <pid>` (Linux, macOS) escribe cada hilo, el de la ventana con su pila, en `crash.log` y la ventana sigue; una ventana que deja de responder durante 5 s escribe uno por sí misma. Adjunta `crash.log` al informe de error ([LOGS_es.md](LOGS_es.md)).

## Sin ventana, o lenta

Ejecuta `axross-files-matrix --adapters` y pega el resultado en el informe de error ([GPU_es.md](GPU_es.md)).

## Parpadea

Muy abajo al volar alto, en el borde de un distrito: inicia con `--debug-lod` y envía 10 s de su salida.

- Un cuadro sobre la vista (y una línea en stderr por segundo) muestra: distritos y teselas que cambian de forma por segundo, cajas dibujadas, altura del ojo, plano cercano (profundidad invertida, sin plano lejano), MSAA, si la vista cuenta como en movimiento, el modo de alturas, el adaptador y la API.
- Muchos cambios por segundo con la vista en reposo: el nivel de detalle.
- Ninguno mientras parpadea: la profundidad, el suavizado de bordes o el controlador; di cuál en el informe.
- Los cambios son graduales a propósito: un distrito crece hasta sus edificios o se hunde en su bloque en un tercio de segundo, y muy alto debe superar su umbral en una cuarta parte antes de cambiar.
- El parpadeo conocido en lo alto era shimmer (detalle fino que pasa a un píxel o más por fotograma). La corrección:
  - atenúa el detalle hasta su luz media según su velocidad en pantalla;
  - atenúa los nombres mientras pasan;
  - mezcla una vista rápida con su media lenta;
  - así una picada en lo alto tiembla cerca de una treintava parte de lo que lo hacía a 120 y 240 fps (`tests/shimmer.rs`).

## La imagen se atenúa un momento

El guardián de destellos suavizó una parte que iba a destellar ([FLASH_SAFETY_es.md](FLASH_SAFETY_es.md)).
