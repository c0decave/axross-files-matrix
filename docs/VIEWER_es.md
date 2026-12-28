[English](VIEWER.md) · [Deutsch](VIEWER_de.md) · [Polski](VIEWER_pl.md) · **Español**

# El visor

Volver al [README completo](README-full_es.md#el-visor).

**V** (o *Ver aquí* en el inspector) abre el archivo elegido en la ciudad:
un panel junto a su edificio, unido a él por una línea, una pantalla iluminada sobre el
edificio.

- Lee el archivo donde está - el disco, o cualquier backend del servidor de
  axross (`read_file` en ventanas de como máximo 4 MB, fuera del hilo de la ventana,
  con progreso y Cancelar; un servidor silencioso se comunica a los 30 s).
- El tipo sale del contenido (los primeros bytes), no del nombre.

| Tipo | Se muestra |
|---|---|
| Imágenes | PNG, JPEG, como máximo 32 MB, tamaño leído antes de decodificar (las demás se nombran y se ofrecen a axross) |
| Texto, Markdown, código | un megabyte cada vez («Leer el siguiente megabyte»), líneas largas cortadas, caracteres de control escapados; marcas de orden de bytes UTF-8/16/32 |
| PDF | el texto de sus páginas, página a página (← →), título y autor - aquí no hay renderizador: las páginas dibujadas son cosa de axross |
| Sonido (WAV, MP3, FLAC, Ogg) | duración, formato, etiquetas, la forma de onda de un WAV - no se reproduce (lo reproduce el reproductor de axross) |
| Vídeo (MP4, Matroska, AVI) | duración y tamaño de imagen - no se reproduce |
| Archivos comprimidos | entradas de ZIP, TAR y TAR comprimido con gzip (los demás se nombran) |
| SQLite | tablas (← →), columnas, las primeras 200 filas, leídas del formato del archivo |
| Cualquier otra cosa | hexadecimal |

- Esc cierra; las flechas y Re Pág/Av Pág desplazan; Izquierda/Derecha pasan las páginas PDF y
  las tablas.
- *Abrir en axross* usa los visores propios de axross (visor de imágenes, visor de
  Markdown, navegador SQLite, reproductor multimedia).
- El panel es opaco y se coloca en el lado con más espacio; el inspector
  apunta entonces a él.

## Archivos hostiles

Cada decodificador toma los bytes como no fiables.

- **Presupuestos por lectura**:
  - 8 s de trabajo, 64 MB conservados;
  - un flujo comprimido detenido a 16 MB (64 MB por archivo);
  - como máximo 500 páginas PDF de 200 000 caracteres y 2 millones en total,
    200 000 objetos PDF, un límite de recursión;
  - nombres de archivos cortados a 240 caracteres (4 MB de nombres en total), celdas de base
    de datos a 32 caracteres;
  - el perfil de color y el texto comprimido de un PNG omitidos, tamaños comprobados
    antes de reservar memoria;
  - los bucles comprueban el presupuesto y cancelan por objeto/entrada.
- **Linux**: los lectores se ejecutan en un proceso propio (`--viewer-child`)
  limitado a 1,5 GB de espacio de direcciones y 12 s de CPU; un lector que lo supera termina
  su propio proceso y la ventana lo dice. macOS y Windows leen en el mismo proceso,
  con los mismos presupuestos.
- **Sin tuberías ni dispositivos colados**: un archivo local se toma mediante un descriptor
  que no sigue ningún enlace y no abre nada (`O_PATH | O_NOFOLLOW`), se comprueba que
  sea un archivo regular y luego se abre a través de él (Linux; sin bloqueo en otros sistemas).
  Ningún acceso al disco en el hilo de la ventana.
- **Las lecturas remotas** se detienen ante una cancelación entre llamadas y renuncian a un servidor
  que devuelve repetidamente menos de una cuarta parte de lo pedido; un axross que
  ignora el desplazamiento (anterior a 0.15.177) se nombra.
- Un pánico en un lector es un error mostrado. Nunca se ejecuta ni se escribe nada.
  Las líneas se cortan antes de la maquetación; solo se maqueta lo que está a la vista.
- **Probado**: un corpus hostil (campos de tamaño 2^64, cadenas y objetos
  PDF interminables, bombas de descompresión, archivos con millones de entradas, un perfil PNG que
  se infla hasta 400 MB) y un fuzzer mantienen a cada lector dentro de estos presupuestos en Linux, macOS y Windows; la ventana dibuja los
  archivos hostiles en una GPU en una prueba.

## Calma y privacidad

- Un archivo que la vista de acceso dice que no puedes leer no se muestra.
- Un archivo nuevo se muestra como máximo dos veces por segundo y aparece en fundido; los desplazamientos con teclas
  y las páginas, como máximo dos veces por segundo, con fundido.
- El panel es parte de la imagen vigilada (las pruebas someten al medidor de destellos las teclas mantenidas sobre texto,
  Markdown, hexadecimal, PDF y tablas, y la rueda).
- El modo anónimo desactiva el visor (y cierra uno abierto); los archivos de la demo
  muestran contenido inventado.

## Nombres en cualquier escritura

- Las fuentes de egui dibujan latín, griego y cirílico.
- Para CJK, árabe, hebreo, escrituras índicas, tailandés y símbolos, la ventana
  busca en las fuentes del sistema (en su propio hilo, unos pocos segundos como máximo) -
  en Linux, p. ej., `fonts-noto-cjk` y `fonts-noto-core`.
- `AFM_FONT_DIRS` añade carpetas donde buscar.
- Un carácter que ninguna fuente tiene es un recuadro.
