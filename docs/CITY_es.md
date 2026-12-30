[English](CITY.md) · [Deutsch](CITY_de.md) · [Polski](CITY_pl.md) · **Español**

# Lo que ves

Volver al [README completo](README-full_es.md#lo-que-ves).

## La ciudad

- **Islas**: el equipo en el centro, los montajes locales en un anillo a su alrededor,
  los backends remotos de axross más lejos (azulados); haces desde un disco
  del equipo hasta las islas que hay en él.
- **Edificios**: color por tipo (aquí el de Matrix; cada diseño tiene el suyo):
  - código fuente verde brillante, documentos pálidos, imágenes verdeazulado, vídeo lima,
    audio menta, archivos comprimidos dorado, programas verde oscuro, datos azul,
    configuración verde suave;
  - los archivos cambiados hace poco brillan y tienen más ventanas iluminadas.
- **Bloques**: un distrito lejano como un solo bloque del color de lo que más
  lo llena, tan alto como el percentil 90 de sus edificios, los más altos aún
  en pie como torres; de lejos la ciudad se dibuja algo más alta.
- **Contornos**: discontinuo - una carpeta aún no leída; ámbar - una carpeta que no
  se pudo leer. La leyenda (L) lo explica todo.
- **Tamaños**: según el espacio que ocupa un archivo en el disco (un archivo disperso de 4 GB es pequeño),
  todo archivo con una huella mínima; un ajuste dimensiona por longitud.

## Diseños

*Ajustes › Diseño* cambia en vivo: el antiguo y el nuevo se mezclan a lo largo de 1,2 s (nunca
un corte), un cambio a la vez.

| Diseño | Aspecto | Vuelos |
|---|---|---|
| **Matrix** (predeterminado) | torres de cristal verde, ventanas iluminadas, código que baja por las más altas, lluvia digital, líneas de escaneo | hacia arriba, a través, hacia abajo |
| **Datastream** - estilo de *Hackers* (1995) | torres de cristal azul oscuro con líneas de texto brillante del color de su tipo; flujos lentos de luz que suben por el texto; espacio azul negruzco profundo | vuelos curvos que se inclinan unos grados |
| **Lightgrid** - estilo de *Tron* | bloques oscuros mates trazados con líneas nítidas de luz (bordes, una banda bajo la cima, un borde de tejado) en cian, naranja y blanco; suelo brillante con una cuadrícula emisiva; bruma verdeazulada; una línea de luz en el horizonte | curvas suaves con un ligero alabeo |

- El texto de Datastream es un patrón de glifos, no nombres de archivo (las etiquetas, el inspector
  y la búsqueda nombran los archivos como en todas partes).
- Ambos diseños nuevos cumplen la regla de destellos por sí solos - con el guardián apagado - en cada
  ventana y tasa de refresco que miden las pruebas (C 1 como máximo; nada velado
  con el guardián encendido): [FLASH_SAFETY_es.md](FLASH_SAFETY_es.md#los-diseños).
- *Reducir el movimiento* detiene sus flujos y usa el vuelo clásico sin alabeo.
- *Ajustes › Detalle bajo* (GPU más débiles): una muestra por píxel; el detalle
  costoso (líneas de texto, flujos, brillo, bandas trazadas, cuadrículas finas) se dibuja como su
  luz media.

## Alturas: horizonte, logarítmica, tamaño real

**B** (o la primera línea de la leyenda, o *Ajustes › Alturas*); en el mapa, con la
vista quieta, la ciudad crece hasta las nuevas alturas en un segundo; en vuelo
están ahí al instante.

| Modo | Altura |
|---|---|
| **Horizonte** (predeterminado) | raíz cuadrada del tamaño, algo de variedad, como máximo 3/10 de la isla - para volar a través, no real |
| **Logarítmica** | cada multiplicación por diez el mismo escalón, desde 1 KB a ras de suelo hasta el archivo más grande |
| **Tamaño real** | lineal en bytes: 10 GB se alza 1000 veces más que 10 MB; la huella sigue siendo la del treemap |

Tamaño real:

- Una escala para toda la ciudad: el archivo más grande de todos se alza 8/10 del lado
  de la isla más grande.
- **Shift+B**: cada isla su propia escala (su etiqueta más alta indica entonces la
  escala). `/dev`, `/proc`, `/sys` siempre tienen la suya.
- Los archivos demasiado pequeños para verse son astillas discontinuas.
- La leyenda nombra la escala («una escala para la ciudad: 100 m = 1,2 GB ·
  el más alto 12 GB»); el archivo más alto de cada isla lleva su tamaño como etiqueta.
- Un bloque lejano es tan alto como nueve de cada diez de sus archivos, el más alto sobre él a
  su altura real. Nada se eleva desde lejos (los tejados lejanos del horizonte sí).

## Colores: por tipo o por acceso

**P** (o la segunda línea de la leyenda, o *Ajustes › Colores*) colorea por
**acceso** tal como lo ve el usuario que ejecuta el programa.

- Leído del modo, propietario y grupo de cada entrada y de tus grupos, tal como los
  leyó `lstat` (ningún enlace seguido, ningún archivo abierto).
- Root cuenta como root solo con `CAP_DAC_OVERRIDE` / `CAP_DAC_READ_SEARCH`
  (de `/proc/self/status`); el root de un contenedor sin ellos obtiene lo que permite
  el modo.
- Una carpeta que el recorrido no pudo listar se muestra como sin acceso.

| Señal | Significa |
|---|---|
| Color = de quién | tuyo verde, de root azul, de un usuario del sistema (daemon, `nobody`) verdeazulado, de otra persona violeta, desconocido gris (backends remotos) |
| Intensidad = lo que puedes | lectura y escritura completa, solo lectura la mitad, nada atenuado con un borde ámbar (también en los colores de tipo) |
| **Ámbar** | set-user-id o set-group-id |
| **Ámbar pálido** | cualquiera puede cambiarlo (las carpetas sticky como `/tmp` no se marcan) |

- Un bloque lejano toma la clase que cubre la mayor parte de él.
- El inspector muestra propietario, grupo, modo (`rwsr-xr-x`), «puedes: leer,
  ejecutar» y lo que destaca.

Palabras de búsqueda (solas o con un nombre; la leyenda tiene las tres primeras como botones):

| Palabra | Encuentra |
|---|---|
| `is:unreadable` | lo que no puedes leer (una carpeta: listar y entrar) |
| `is:world-writable` | lo que cualquiera puede cambiar |
| `is:setuid`, `is:setgid`, `is:setid` | lo que se ejecuta con los derechos de su propietario o grupo |
| `is:sticky` | carpetas compartidas donde solo los propietarios quitan lo suyo |
| `is:readonly`, `is:writable`, `is:exec`, `is:device` | solo lectura, cambiar, ejecutar; dispositivos, tuberías, sockets |
| `owner:me`, `owner:root`, `owner:system`, `owner:other`, `owner:unknown` | de quién es |

Cobertura:

| Dónde | Qué se lee |
|---|---|
| Un montaje de solo lectura (ISO, instantánea, exportación de solo lectura o montaje bind) | solo lectura para todos |
| Linux y macOS | los bits de modo (las ACL no se leen) |
| Windows | el atributo de solo lectura; una carpeta denegada por ACL se muestra como ilegible; propietarios desconocidos |
| Backends remotos | desconocido |

## Los árboles propios del sistema

`/dev`, `/proc` y `/sys`: islas de un tipo propio (suelo índigo, junto
al equipo), activadas por defecto (*Ajustes*: desactivadas desde el próximo inicio).

| Árbol | Se muestra | Nunca |
|---|---|---|
| **/dev** | dispositivos a cuatro niveles de profundidad; dispositivos de bloque tan grandes como el disco (`/sys/class/block`), de caracteres pequeños; tuberías y sockets; un haz desde cada disco hasta su entrada | abierto, ni siquiera para una vista previa (abrir `/dev/watchdog` lo arma) - solo listado y consultado con `lstat` |
| **/proc** (por memoria) | cada proceso un edificio, `name (pid)`, dimensionado por memoria residente, propiedad de su usuario; los archivos propios de `/proc` listados; releído cada 10 s (no mientras se elige algo de él); vista previa: estado y línea de comandos; un archivo de `/proc` leído como máximo 16 KB en 0,4 s | `self`, `root`, `cwd`, `exe`, `fd/`, `task/` de un proceso seguidos; `kmsg`, `kcore`, `mem`, `pagemap`, `environ` y similares leídos |
| **/sys** | tres niveles, enlaces listados | enlaces seguidos, archivos leídos (algunos actúan al leerse), vistas previas |

- Abrir se rechaza en los tres; nunca se escribe nada allí (una protección dura).
- macOS muestra solo `/dev`; Windows ninguno.
- El modo anónimo cubre los nombres de proceso y desactiva su vista previa.
