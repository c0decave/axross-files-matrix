[English](SYSTEMS.md) · [Deutsch](SYSTEMS_de.md) · [Polski](SYSTEMS_pl.md) · **Español**

# Otros sistemas y apertura de archivos

Volver al [README completo](README-full_es.md#otros-sistemas-y-abrir).

## El menú Teletransporte (T)

Lista cada conexión guardada en el gestor de conexiones de axross con protocolo,
host y estado (no abierto, conectando…, recorriendo, abierto, falló con
el motivo); su filtro busca sistemas, islas, distritos, lugares y resultados
a la vez.

- *ir* conecta mediante el servidor MCP de axross (iniciado en solo lectura con su
  grupo de herramientas `remote`; Fuentes muestra el comando), levanta la isla de inmediato
  («conectando…») y vuela hasta allí.
- Una conexión tiene un límite de tiempo; *cancelar* o Esc la abandona; un fallo se queda
  en la isla y en el menú con *reintentar*.
- Los protocolos vienen del registro de axross en tiempo de ejecución; cada familia (inicios de sesión de shell,
  recursos compartidos, almacenes en la nube, teléfonos, correo, bases de datos, control de versiones)
  tiene su signo y color, las demás un aspecto genérico.
- Un backend sin tamaños recibe huellas iguales y lo dice; los almacenes de correo,
  las bases de datos y los backends lentos se leen carpeta a carpeta a medida que te acercas.
- Un lugar guardado dentro de un sistema lo abre de nuevo. *cerrar* termina un sistema;
  el servidor de axross mantiene abiertos como máximo 8 (la ventana ofrece cerrar el que
  se visitó hace más tiempo).
- **No se pide ni se guarda ninguna contraseña.** Un sistema que la necesita dice «necesita
  desbloquearse en axross» y abre el gestor de conexiones de axross
  (`axross --connection-manager=NAME`).

## Apertura

| Acción | Qué hace |
|---|---|
| *Abrir en axross* (O) | `axross -- PATH`, para un backend remoto `axross --profile=NAME -- PATH`; pregunta una vez a axross si acepta una ruta - un axross más antiguo se declara demasiado antiguo, no se inicia nada más |
| *Mostrar en el gestor de archivos* | abre la carpeta del archivo y no ejecuta nada |
| *Abrir* (Shift+O) | entrega el archivo al programa predeterminado del sistema |

- Los archivos de uso diario (texto, código, documentos, archivos comprimidos, imágenes, sonido, vídeo,
  PDF) se abren al instante cuando sus primeros bytes coinciden con su nombre.
- **Pregunta primero** (y ofrece el gestor de archivos) por:
  - programas, scripts, entradas de escritorio, accesos directos, ejecutables;
  - enlaces, tuberías, dispositivos;
  - contenido bajo un nombre falso (una página web llamada `.png`);
  - cualquier cosa en medios extraíbles o de red;
  - tipos desconocidos (a los que se puede decir que no pregunte más; *Ajustes › Apertura*
    lo deshace).

## Con axross

[axross](https://github.com/c0decave/axross) es el gestor de archivos al que
pertenece esta ciudad. Con **axross 0.15.186 o posterior**:

| Qué | Cómo | Necesita |
|---|---|---|
| Otros sistemas como islas | el servidor MCP de axross lista sus backends y conexiones guardadas; el Teletransporte (T) las abre (solo lectura, ningún secreto pedido ni guardado) | el servidor MCP |
| *Abrir en axross* (O) | `axross -- PATH`; para un sistema `axross --profile=NAME -- PATH` | axross 0.15.186+ en el PATH |
| Desbloquear un sistema | `axross --connection-manager=NAME` abre el gestor de conexiones, donde se guarda la contraseña | axross 0.15.186+ |

El servidor MCP se encuentra en este orden (nunca mediante un shell):

1. el comando de *Ajustes › Comando del servidor*;
2. `axross-headless-mcp` en el PATH (`pip install axross-headless-mcp`);
3. `axross --mcp-server` (el propio axross);
4. `uvx --offline axross-headless-mcp` (un paquete que uv ya tiene; los ajustes
   pueden dejar que uv lo descargue).

- *Fuentes* dice lo que se encontró: el programa axross y si abre
  rutas, el nombre, la versión, el número de herramientas y el comando del servidor - o cómo
  instalarlo.
- Un servidor que termina se inicia de nuevo (tras 2, 4, 8 ... s) y los sistemas
  abiertos se reabren en sus islas.
- Uno que sigue terminando en el minuto siguiente a su inicio se abandona tras cinco
  intentos (*reintentar* en Fuentes).
