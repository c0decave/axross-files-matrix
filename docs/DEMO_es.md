[English](DEMO.md) · [Deutsch](DEMO_de.md) · [Polski](DEMO_pl.md) · **Español**

# La demo y el modo anónimo

Volver al [README completo](README-full_es.md#la-demo).

## La demo

`axross-files-matrix --demo` (o *Iniciar la demo* en Fuentes, en la pantalla
vacía, u ofrecida una vez en el primer inicio) vuela por una ciudad y un
equipo inventados. No se lee nada de los discos ni de la máquina; no se inicia ningún servidor MCP.

| Parte | Qué tiene |
|---|---|
| **La ciudad** | la carpeta personal de un portátil (fotos por año y mes, música por artista y álbum, proyectos con un `node_modules` de decenas de miles de archivos diminutos, una carpeta anidada a sesenta niveles, un rincón recién cambiado que brilla) y un NAS (películas, series, copias de seguridad con un archivo de un terabyte - la torre más alta) |
| **Sistemas** (menú Teletransporte) | un servidor web por SSH y un bucket en la nube (abiertos), un teléfono (lento al conectar), una impresora que necesita desbloqueo, un viejo servidor FTP cuya conexión falla |
| **El equipo** | dieciséis núcleos ocupados, memoria, discos unidos con haces a la carpeta personal y al NAS |
| **Recorrido** | con subtítulos, dura hasta una tecla o un clic; *Recorrido* en Fuentes lo reinicia |

- La búsqueda, el inspector, las vistas previas (contenido inventado) y el Teletransporte funcionan; Abrir dice
  que es un archivo de demo. Una insignia *DEMO* en la barra.
- `--demo-scale F`: F veces más grande; la misma semilla hace la misma ciudad.
- **Ajustes propios, solo en memoria**:
  - tus carpetas de Fuentes, lugares, el comando del servidor y los tipos de «no preguntar más» ni se
    muestran ni se leen;
  - no se ejecuta el axross de esta máquina; no se nombra el modelo de la GPU; el
    archivo de ajustes queda intacto;
  - solo se hereda Reducir el movimiento; el Movimiento intenso está desactivado
    (`tests/demo_private.rs`).

## Modo anónimo

Para capturas de pantalla, grabaciones y demostraciones: `--anonymous` (o F9, la insignia *anónimo* de la barra,
o *Ajustes › Anónimo desde el inicio*).

| Modo | Muestra |
|---|---|
| **replace** (predeterminado) | un nombre inventado para cada archivo y carpeta, estable mientras vuelas, del mismo tipo (un `.heic` se muestra como `.jpg`) y de longitud parecida; con una clave aleatoria en cada inicio (o conservada: *Los mismos nombres inventados en cada inicio*) - no reversible |
| **hide** | una palabra por elemento («carpeta», «imagen») |

- **Cubre**:
  - nombres de edificios y distritos, títulos de islas (puntos de montaje, dispositivos),
    descripciones emergentes;
  - el inspector (ruta, modelo del equipo y números de serie, host, modelo de GPU; los tamaños
    y las fechas se quedan);
  - el menú Teletransporte (conexiones, hosts, usuarios, lugares), Fuentes (comando
    del servidor oculto), la línea de estado;
  - los mensajes (los errores solo como su tipo: «se rechazó la conexión»);
  - `--dump-city --anonymous`.
- **Desactivados mientras está activo**: búsqueda, vista previa, visor, Abrir (revelarían nombres reales).
- Es una forma de mostrar, no cifrado: la caché de recorridos y los ajustes conservan
  los nombres reales; los programas que inicias (axross, un gestor de archivos) muestran los suyos.
