[English](README.md) · [Deutsch](README_de.md) · [Polski](README_pl.md) · **Español**

# axross-files-matrix

Tus puntos de montaje como una ciudad 3D por la que vuelas, con acceso real a los archivos:
las carpetas son distritos, los archivos son edificios y cada montaje (y, con
[axross](https://github.com/c0decave/axross), cada sistema remoto) una isla.
Tres diseños - Matrix, Datastream al estilo *Hackers*, Lightgrid al estilo *Tron* -
en Linux, macOS y Windows; VR (OpenXR) como vista previa.

![Flying over a city of 200 000 files under the digital rain](https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/matrix.png)

<table>
  <tr>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/design-datastream.png" alt="The Datastream design: towers of glowing text in deep blue space"></td>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/design-lightgrid.png" alt="The Lightgrid design: edge-lit blocks on a glossy neon grid"></td>
  </tr>
  <tr>
    <td align="center"><b>Datastream</b> - a <i>Hackers</i>-style 90s cyberspace</td>
    <td align="center"><b>Lightgrid</b> - a <i>Tron</i>-style neon grid world</td>
  </tr>
  <tr>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/hardware.png" alt="The machine's island: cores, memory, cards, disks"></td>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/viewer.png" alt="The viewer: a PDF's pages beside its building"></td>
  </tr>
</table>

<sub>Árboles inventados (`--synthetic`, `--demo`), renderizados por las pruebas. Más
imágenes: [el README completo](docs/README-full_es.md#capturas-de-pantalla).</sub>

## Por qué axross-files-matrix

- **Mira adónde fue el espacio** - B cambia al tamaño real: un archivo de 10 GB se alza 1000 veces más que uno de 10 MB.
- **Cada montaje una isla** - discos locales, montajes, `/dev`, `/proc` y `/sys`, y los sistemas remotos de axross.
- **Árboles enormes** - cientos de miles de archivos; la ciudad crece mientras recorre y arranca al instante desde su caché.
- **Tres diseños** - lluvia Matrix, Datastream al estilo *Hackers*, Lightgrid al estilo *Tron*, intercambiables en vivo.
- **Seguridad de un vistazo** - P colorea por acceso; busca `is:setuid`, `is:world-writable`, `owner:root`.
- **Teletransporte a otros sistemas** - SFTP, SMB, S3, WebDAV, teléfonos ... a través de axross, aquí no se guarda ninguna contraseña.
- **Ver archivos en la ciudad** - imágenes, texto, PDF, SQLite, archivos comprimidos, datos de sonido y vídeo, hexadecimal; los archivos hostiles se mantienen dentro de presupuestos.
- **Solo lectura** - no cambia nada en ningún disco.
- **Protegido contra destellos** - toda la ventana se mide en la GPU y se ajusta a WCAG 2.3.1 y 2.3.2.
- **Privado por diseño** - sin telemetría, un modo anónimo para capturas de pantalla, una demo que no lee nada tuyo.

> **Aviso de fotosensibilidad.** La ciudad se mueve (lluvia digital, vuelos,
> el warp del teletransporte). Está protegida contra destellos, pero no se garantiza que
> sea segura para todos; el *Movimiento intenso* queda fuera de esa garantía, *Ajustes › Reducir
> el movimiento* detiene la lluvia y el warp. Si tú o quien esté mirando tiene epilepsia
> o se encuentra mal, detente. Detalles: [docs/FLASH_SAFETY_es.md](docs/FLASH_SAFETY_es.md).

## Inicio rápido

**Instala** desde la [última versión](https://github.com/c0decave/axross-files-matrix/releases/latest)
(cada archivo está en el `SHA256SUMS` firmado por el mantenedor) o con cargo:

| Sistema | Descargar |
|---|---|
| Linux x86_64 (glibc 2.34+) | `axross-files-matrix-X.Y.Z-x86_64.AppImage` / `...-linux-x86_64.tar.gz` |
| Linux x86_64 con VR (vista previa) | `axross-files-matrix-X.Y.Z-linux-x86_64-vr.tar.gz` |
| macOS (Apple silicon, Intel) | `axross-files-matrix-X.Y.Z-macos-universal.dmg` - sin notarizar: una vez *Privacidad y seguridad › Abrir igualmente* |
| Windows x64 | `axross-files-matrix-X.Y.Z-windows-x64.zip` |
| Cualquiera, desde el código fuente | `cargo install axross-files-matrix` (VR: `--features vr`) |

Necesita una GPU accesible mediante Vulkan, Metal, DirectX 12 u OpenGL.

**Ejecutar:**

```sh
axross-files-matrix            # cada punto de montaje como isla, el equipo en el centro
axross-files-matrix ~/src      # solo estas carpetas
axross-files-matrix --demo     # una ciudad inventada con recorrido guiado: no se lee nada tuyo
axross-files-matrix --adapters # qué GPU y API encuentra (para un informe de error)
axross-files-matrix --vr       # en un visor VR mediante OpenXR (Linux, compilación con VR)
```

**Volar:** W A S D, arrastrar con el botón derecho para mirar; el clic elige, T teletransporta, / busca
(N siguiente resultado), B alturas, P colores de acceso, V muestra un archivo, H o F1 todas las
teclas, Ctrl+Q sale.

**Con axross** (0.15.186 o posterior) sus sistemas remotos también son islas y
*Abrir en axross* (O) funciona - [detalles](docs/README-full_es.md#con-axross).

**VR es una vista previa**: aún no se ha ejecutado en un visor real. Empieza sentado,
despeja el área de juego, quítate el visor si te encuentras mal -
[VR](docs/README-full_es.md#vr), guía en alemán [docs/VR-LINUX.de.md](docs/VR-LINUX.de.md).

**Red:** una comprobación de actualizaciones al día en GitHub, solo si lo permites (*Siempre*, *Sí*, *No*; *Ajustes › Actualizaciones*).

## Más

- [El README completo](docs/README-full_es.md) - cada función, tecla y ajuste, privacidad, solución de problemas, compilación
- [Fotosensibilidad](docs/FLASH_SAFETY_es.md) - [Rendimiento](docs/PERFORMANCE.md) - [Versiones](docs/RELEASING.md) - [Cambios](CHANGELOG.md)
- Errores y preguntas: [GitHub Issues](https://github.com/c0decave/axross-files-matrix/issues)
- Licencia: Apache-2.0 ([LICENSE](LICENSE)); terceros: [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md)
