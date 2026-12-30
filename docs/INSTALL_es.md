[English](INSTALL.md) · [Deutsch](INSTALL_de.md) · [Polski](INSTALL_pl.md) · **Español**

# Instalar axross-files-matrix

Volver al [README completo](README-full_es.md#instalar).

## Archivos

Cada [versión](https://github.com/c0decave/axross-files-matrix/releases)
tiene los archivos y su `SHA256SUMS` (firmado por el mantenedor):

| Sistema | Archivo |
|---|---|
| Linux x86_64 (glibc 2.34+) | `axross-files-matrix-X.Y.Z-x86_64.AppImage`, o `...-linux-x86_64.tar.gz` |
| Linux x86_64 con VR (vista previa) | `axross-files-matrix-X.Y.Z-linux-x86_64-vr.tar.gz` |
| macOS (Apple silicon e Intel) | `axross-files-matrix-X.Y.Z-macos-universal.dmg` |
| Windows x64 | `axross-files-matrix-X.Y.Z-windows-x64.zip` |
| cargo | `cargo install axross-files-matrix` (con VR: `--features vr`) |

## Notas

- **GPU**: todo lo que alcance Vulkan, Metal, DirectX 12 u OpenGL (un renderizador por software funciona, despacio): véase [GPU_es.md](GPU_es.md).
- **macOS**: sin notarizar. El primer inicio se rechaza («no se puede verificar»):
  - una vez *Ajustes del Sistema › Privacidad y seguridad › Abrir igualmente* (o Control-clic en el Finder › *Abrir*);
  - comprueba antes la descarga con el `SHA256SUMS` firmado.
- **Otros sistemas** necesitan axross ([SYSTEMS_es.md](SYSTEMS_es.md#con-axross)). Sin él: solo carpetas y montajes locales; todo lo demás funciona.

## Actualizaciones

- Antes de la comprobación automática (al iniciar y luego una vez al día) el programa te pregunta: *Siempre*, *Sí* (esta vez) o *No*. No se envía nada antes de tu respuesta.
- La comprobación pregunta a la API de GitHub (`api.github.com`) si hay una versión más nueva.
- Una petición que solo nombra el programa y su versión (GitHub ve tu dirección, como en cualquier petición web).
- *Ajustes › Actualizaciones*: preguntar siempre (por defecto), permitir siempre o nunca; y solo avisar o descargar la versión nueva. Una comprobación que inicias tú no se pregunta.
- Una versión descargada: su `SHA256SUMS` firmado se comprueba con la clave fijada en el programa y luego se instala para el próximo inicio.
