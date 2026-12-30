[English](INSTALL.md) · **Deutsch** · [Polski](INSTALL_pl.md) · [Español](INSTALL_es.md)

# axross-files-matrix installieren

Zurück zum [ausführlichen README](README-full_de.md#installieren).

## Dateien

Jedes [Release](https://github.com/c0decave/axross-files-matrix/releases)
hat die Dateien und ihre `SHA256SUMS` (vom Maintainer signiert):

| System | Datei |
|---|---|
| Linux x86_64 (glibc 2.34+) | `axross-files-matrix-X.Y.Z-x86_64.AppImage` oder `...-linux-x86_64.tar.gz` |
| Linux x86_64 mit VR (Vorschau) | `axross-files-matrix-X.Y.Z-linux-x86_64-vr.tar.gz` |
| macOS (Apple Silicon und Intel) | `axross-files-matrix-X.Y.Z-macos-universal.dmg` |
| Windows x64 | `axross-files-matrix-X.Y.Z-windows-x64.zip` |
| cargo | `cargo install axross-files-matrix` (mit VR: `--features vr`) |

## Hinweise

- **GPU**: alles, was Vulkan, Metal, DirectX 12 oder OpenGL erreichen können (ein Software-Renderer geht, langsam) - siehe [GPU_de.md](GPU_de.md).
- **macOS**: nicht notarisiert. Der erste Start wird abgelehnt („kann nicht überprüft werden“):
  - einmal *Systemeinstellungen › Datenschutz & Sicherheit › Trotzdem öffnen* (oder Control-Klick im Finder › *Öffnen*);
  - prüfe den Download vorher gegen die signierte `SHA256SUMS`.
- **Andere Systeme** brauchen axross ([SYSTEMS_de.md](SYSTEMS_de.md#mit-axross)). Ohne es: nur lokale Ordner und Mounts - alles andere geht.

## Updates

- Vor der automatischen Prüfung (beim Start, dann einmal am Tag) fragt das Programm dich: *Immer*, *Ja* (dieses Mal) oder *Nein*. Vor deiner Antwort wird nichts gesendet.
- Die Prüfung fragt die API von GitHub (`api.github.com`), ob ein neueres Release erschienen ist.
- Eine Anfrage, die nur das Programm und seine Version nennt (GitHub sieht deine Adresse, wie bei jeder Webanfrage).
- *Einstellungen › Updates*: immer fragen (Voreinstellung), immer erlauben oder nie; dazu nur melden oder das neue Release holen. Eine Prüfung, die du selbst startest, wird nicht erfragt.
- Ein geholtes Release: seine signierte `SHA256SUMS` wird gegen den im Programm festgelegten Schlüssel geprüft und dann für den nächsten Start eingespielt.
