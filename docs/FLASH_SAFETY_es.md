[English](FLASH_SAFETY.md) · [Deutsch](FLASH_SAFETY_de.md) · [Polski](FLASH_SAFETY_pl.md) · **Español**

# Fotosensibilidad

Volver al [README](../README_es.md).

La ciudad se mueve: la lluvia digital cae, la cámara vuela, el teletransporte
distorsiona la imagen, los resultados de la búsqueda respiran despacio. Aquí se describe lo que se hace para que la imagen no
destelle y lo que no se afirma:

## Por diseño

- **Ningún corte brusco de toda la imagen.** Los vuelos arrancan y frenan con suavidad; el
  teletransporte ocurre como máximo dos veces por segundo, su warp es una estela breve y un pequeño
  ensanchamiento de la vista, no un blanco total.
- **Luz lenta.** Las torres de los procesadores siguen la carga suavizada a lo largo de un segundo;
  el resalte del edificio elegido respira a 0,4 Hz, los pilares de la búsqueda a
  0,3 Hz, ambos muy dentro de la regla; los glifos de la lluvia cambian celda a
  celda, cada uno o dos segundos.
- **Ningún rojo saturado.** Ningún color de edificio es rojo saturado (una prueba comprueba
  el tema); las carpetas que no se pueden leer son ámbar.
- **Líneas de escaneo estáticas.** Nunca se mueven ni parpadean.
- **Calma donde algo pasa a toda velocidad, con cualquier tasa de fotogramas.** Un detalle que se repite
  cada pocos píxeles - ventanas iluminadas, las motas de paredes y tejados lejanos, el
  código de las torres, el resplandor de los bordes, los pilares de la búsqueda, los glifos de la lluvia en un
  giro - hace destellar cada píxel por el que pasa tantas veces como
  pasa: su velocidad en la pantalla en píxeles por segundo dividida por su tamaño en
  píxeles. El shader de la ciudad lo calcula para cada punto (a partir de la
  velocidad del ojo y del giro de la vista, en cualquier dirección de vuelo - también
  de frente, donde la imagen crece desde el punto al que se vuela)
  y cede el detalle a su luz promedio desde un pase y medio por segundo, del todo desde tres y medio
  (siete transiciones: más de las seis de la regla). Las caras grandes cercanas conservan su detalle; una ciudad densa bajo un
  vuelo rápido o una picada conserva sus colores y su luz promedio, no su
  destello. Esto se mide en píxeles por segundo, así que vale igual a
  60, 120 o 240 fotogramas por segundo - una pantalla muestra lo que hay en ella
  cada vez que se refresca, y el detalle fino que pasa a 30 fotogramas por
  segundo se muestrea con demasiada tosquedad para mostrar lo que muestra una pantalla de 60 Hz. El
  movimiento de la vista se sigue en pocos fotogramas desde que empieza (el calmado
  está desde los primeros fotogramas de una picada o un giro) y se suelta a lo largo de
  medio segundo. Y mientras la vista se mueve (un giro con Q o E, un vuelo
  junto a cosas cercanas, la rueda - no una deriva lenta), la imagen
  mostrada se mezcla con su propio promedio lento (un tercio de segundo; de
  nada a un 55 % a medida que crece el movimiento - la mezcla de un giro está ahí en pocos
  fotogramas, la de un desplazamiento entra con suavidad, ambas mantenidas medio segundo antes de
  soltarse, para que una pausa o un giro de vuelta no haga bombear la imagen entre nítida
  y mezclada): las formas grandes - las caras de las torres
  y sus contornos contra el cielo - barren cada píxel con menos nitidez, un
  poco como el desenfoque de movimiento. Sin ello, un giro a 120 fotogramas por segundo barría
  un cuarto de un campo en 40 ms once veces por segundo según el medidor; con
  ello, ninguna. Q y
  E giran 45° por segundo (80° con Shift). Los vuelos terminan lejos de las torres y
  arrancan y frenan con suavidad; el zoom de la órbita se detiene sobre un tejado y se acerca o aleja como mucho al doble por segundo, por fuerte que se gire la rueda (un zoom constante, no la
  ciudad saltando muesca a muesca; las muescas fijan su objetivo como mucho medio segundo
  de zoom por delante - una rueda girada libremente, cientos de muescas por segundo,
  hace zoom como una constante y se detiene poco después de ella); el recorrido de la demo
  vuela más despacio de lo que lo hace «Reducir el movimiento», un vuelo por cada resultado de la búsqueda.
  Los contornos iluminados que pasan más de tres veces y media por
  segundo no se dibujan; su luz queda como un tono tenue de la cara. Hasta
  la 0.2.2 quedaba un séptimo de cada línea, lo bastante brillante para
  destellar: girar muy cerca de una fila de torres altas y apretadas daba
  C 4 - 6 en un punto y C 8 en una prueba con entrada aleatoria (la
  regla permite seis). El guardián no puede detectarlo - sus celdas
  conservan su promedio mientras un peine de líneas así las atraviesa - así
  que la ciudad no debe dibujarlo.
- **La ventana como la muestra una pantalla de 60 Hz, con cualquier tasa de refresco.** Cada
  fotograma mostrado - la ventana entera: la ciudad y todo lo que egui dibuja encima y al lado, texto, resaltes, el campo de búsqueda, el inspector
  - se mezcla con el último mostrado según la parte del fotograma en una
  sesentava de segundo (todo a 60 Hz o más lento, la mitad a 120, un
  cuarto a 240; una imagen quieta se muestra tal cual; un corte empieza de nuevo;
  «Movimiento intenso» conserva los fotogramas nítidos): el detalle fino barrido - ventanas
  iluminadas y bordes bajo un zoom - se calma hacia lo que muestra una pantalla de 60 Hz. Se calma, no se elimina: una imagen que cambia con cada
  fotograma sigue oscilando un tercio de su contraste a 120 Hz y dos
  tercios a 75 Hz - el guardián de destellos vigila el fotograma mostrado para eso (véase
  El guardián de destellos). La mezcla es exponencial, no una ventana de una
  sesentava: un cambio todavía muestra un rastro de lo que había antes tras una
  sesentava de segundo - alrededor de un tercio a 240 Hz (32 %), un cuarto a
  120 - una décima tras una treintava (10 %, 6 %) y nada que ver tras una
  veintena (3 %, 2 %; la constante de tiempo es 14,5 ms a 240 Hz, 12 ms a
  120).
  En una pantalla de 240 Hz un cambio de la ventana está completo en nueve décimas
  tras unos 33 ms, donde una pantalla de 60 Hz lo muestra en su único fotograma:
  una estela tenue, el precio de no tener parpadeo más rápido que 60 Hz. La review 9 encontró que la rueda girada a 240
  muescas por segundo leía C 11 a 240 Hz en la ventana de media pantalla
  (C 0 a 60 Hz: un parpadeo tan rápido no se muestra a 60 Hz) - las celdas
  de 16 píxeles del guardián lo promedian, así que nunca se velaba; ahora C 0.
- **Cambios de aspecto mezclados en el mapa, al instante en vuelo.** Las
  alturas (horizonte, logarítmica, tamaño real) y los colores (por tipo,
  por acceso) cambian a lo largo de 1,2 s en el mapa (órbita), con la vista
  quieta, alturas y colores mezclados, y como máximo dos veces por segundo:
  una B o P mantenida espera su turno (una prueba pulsa P cada 0,15 s y
  mantiene la imagen sin proteger en el medidor). En vuelo libre, mientras
  la vista se mueve y en un visor, las nuevas alturas están ahí al instante,
  un solo cambio de la imagen (los colores nuevos solos se siguen mezclando),
  y un crecimiento en curso termina de inmediato cuando la vista empieza a
  moverse: los edificios que crecen junto al ojo
  durante el vuelo barren sus bordes iluminados por la vista muchas veces
  por segundo (hasta la versión 0.2.2 un vuelo así leía C 17 - la regla
  permite seis - y el guardián no veía líneas tan finas).
- **Sin apariciones bruscas.** Un distrito lejano que se abre en sus edificios o
  se cierra en un solo bloque lo hace a lo largo de un tercio de segundo: el bloque
  se hunde en su suelo mientras los edificios suben desde su parte superior, con su
  color y su luz, hacia los suyos - nada aparece ni desaparece
  de golpe; a gran altura, un distrito debe superar su umbral en un cuarto
  antes de cambiar.
- **El visor está vigilado como la ciudad.** Lo que egui dibuja sobre la
  ciudad - el panel del visor y su línea, los nombres - lo dibuja el
  renderizador de la ciudad en una imagen propia y lo coloca sobre la escena
  antes de que el guardián la mida (`src/app/overlay.rs`): el guardián
  mide, promedia y vela el panel como a las torres. Su
  contenido está quieto (no se reproduce ningún vídeo ni imagen animada). Un archivo
  nuevo se muestra como máximo dos veces por segundo y aparece en fundido en 0,3 s, así que
  abrir imágenes en blanco y negro una tras otra tan rápido como van las teclas
  queda dentro de la regla (una prueba lo hace diez veces por segundo: 3
  transiciones en un segundo; 10 sin el límite). Un desplazamiento o una página con las
  teclas o los botones se muestra como máximo cada medio segundo - las repeticiones de una tecla
  mantenida se suman - y se funde en 0,3 s: un patrón que
  se invierte con cada salto (la mitad del panel iluminándose mientras la otra mitad se oscurece
  cuenta como dos transiciones) se invierte dos veces por segundo como máximo. La review 8 encontró
  que un archivo de franjas (una línea de bloques, una línea vacía) desplazado con
  una flecha mantenida leía 30 transiciones por segundo: el panel se dibujaba entonces
  después del guardián, y cada repetición de tecla lo movía una línea.
  `tests/viewer_flash.rs` somete teclas mantenidas sobre franjas de texto, Markdown, un
  volcado hexadecimal, páginas PDF y tablas SQLite, y la rueda, al medidor:
  las franjas con Flecha abajo mantenida a 30 y 20 pulsaciones por segundo leen C 5 y
  3, las bandas con Re Pág a 30 y 15 C 2 y 4 (review 8: 30, 20, 22
  y 11), Markdown C 5, el volcado hexadecimal C 0, la rueda sobre las franjas C 1
  (el guardián la vela), las franjas a 240 fotogramas por segundo C 1; las páginas PDF
  y las tablas pasadas con la tecla mantenida o una vez cada medio segundo C 0 (sus páginas densas
  llenan una parte pequeña del panel - una comprobación débil). Cada defensa por sí sola mantiene también
  los dos peores: el guardián con el salto de cada tecla mostrado de golpe C 3
  (velado), el espaciado y su fundido con el guardián apagado C 4 y 2.
  La prosa desplazada con la rueda o Re Pág nunca se vela.
- **Toda la ventana es un fotograma vigilado.** La imagen de la ciudad cubre
  toda la ventana, la ciudad en su sitio; todo lo que dibuja egui - las
  barras, el inspector, el panel del visor, los nombres, la ayuda, los ajustes,
  las fuentes, los diálogos, menús, descripciones emergentes y avisos - se toma de egui en
  su propio orden y lo dibuja el renderizador de la ciudad encima, y el guardián
  mide, promedia y vela ese fotograma: ninguna parte de la ventana se
  dibuja después del guardián (la review 9 encontró la vista previa del inspector y la
  ventana de ayuda fuera de él: N mantenida por páginas blancas leía C 40, una H mantenida
  C 20). Además del guardián, lo que cambia la ventana en su conjunto se
  espacia y se funde antes de que el guardián tenga que actuar, en un solo reloj para todo: una
  ventana o una vista abierta o cerrada - con una tecla, un clic en la barra, su
  propio botón de cierre o Esc (los botones Cerrar y Cancelar del propio visor y
  Ver aquí del inspector actúan de inmediato, fundidos: la apertura se espacia
  con el medio segundo del propio visor; la review 11 leyó C 0 para ambos pulsados
  7,5 veces por segundo) - la vista previa del inspector cambiada (la última
  se queda hasta que la siguiente esté lista), la página del visor pasada o su
  panel movido al otro lado - cada uno se funde en 0,3 s, y el
  siguiente llega medio segundo después del último como pronto, sea cual
  sea, de modo que juntos cambian la ventana como máximo dos veces por segundo (cada
  uno con su propio reloj podrían llegar a cuatro; la entrada aleatoria de la review 9 leyó
  C 4). Dos cambios no se espacian, solo se funden, cada uno desde lo que
  se muestra: el modo anónimo (F9: ocultar nombres nunca espera) y la elección
  de un edificio (un clic elige al instante; la vista previa que trae espera su
  turno). Una tecla mantenida no abre ni cierra ninguna ventana más de una vez (solo N
  y Enter, el siguiente resultado de la búsqueda, siguen con la repetición de una tecla); una
  ventana pedida abierta o cerrada antes de su turno la espera como el estado
  pedido, nunca como un interruptor - si se pide lo contrario, nada espera, y Esc retira
  una ventana pedida abierta antes de que se abra (review 10: una H en cola reabría
  la ayuda tras Esc). En un
  fotograma cuya nueva imagen egui aún no ha convertido en textura, el dibujo del último
  fotograma se queda un fotograma más (tres como máximo: una textura que
  nunca llega deja fuera su imagen, la ventana nunca se congela en un
  fotograma antiguo) - egui nunca la dibuja por sí mismo,
  lo que mostraba la nueva imagen de inmediato y luego la fundía desde
  la nada (las vistas previas blancas y negras leían así C 6; ahora C 2).
  `tests/flash_ui.rs` somete N mantenida por escaneos blancos y una H mantenida a
  60, 120 y 240 fotogramas por segundo en las tres ventanas al medidor, y
  la entrada aleatoria - teclas pulsadas y mantenidas, la rueda girada, clics - a 60
  y 240 fotogramas por segundo a C 3 como máximo (cada fotograma espera a que
  se lea una vista previa o una vista, la medida del guardián llega exactamente un fotograma
  después y el nivel de detalle sigue un tiempo de fotograma fijo, de modo que la misma
  entrada lee lo mismo en cualquier máquina: antes de la review 10 una lectura en segundo plano que llegaba un fotograma antes o después la movía entre 2 y 4).
- **Los diseños cumplen la regla por sí mismos** (véase [Los
  diseños](#los-diseños)): el texto de Datastream, sus flujos y las
  líneas de neón de Lightgrid se dibujan de modo que la imagen se mantiene dentro de la regla
  con el guardián apagado.
- **Reducir el movimiento** (Ajustes) detiene la lluvia, el código de las torres y
  el warp, y ralentiza los vuelos; en Datastream detiene los flujos
  y los glifos, y cada diseño vuela entonces al modo clásico, sin alabeo.
  El recorrido de la demo vuela también a ese ritmo más lento, sin el warp.

## El guardián de destellos

Como el de axross-amp, en la salida (`src/flash.rs`, `src/render/post.wgsl`):

- La imagen mostrada se mide en la GPU en una cuadrícula de celdas de 16 x
  16 píxeles en cualquier ventana (80 x 50 a 1280 x 800, 40 x 27 en la ventana
  más pequeña, 640 x 420; desde 2560 x 1600 las celdas crecen): la
  luminancia relativa promedio de cada celda sobre sus píxeles y el valor de rojo saturado (definiciones
  de WCAG), leídos dos fotogramas después. Por encima de 60 Hz el guardián
  juzga dos imágenes y vela según la peor: el fotograma anterior a la
  mezcla de 60 Hz (la mezcla deshecha exactamente, píxel a píxel: lo que muestra una pantalla de 60 Hz) tomado una vez cada sesentava de segundo, el tiempo sobrante
  pasado al siguiente - así que a cualquier tasa de refresco juzga los fotogramas que
  juzga a 60 Hz - y cada fotograma mostrado (esos fotogramas mezclados de nuevo
  como los mezcla la pantalla). El primero atrapa un destello en pleno vuelo
  (review 10: medido solo sobre la imagen mezclada, un escalón llegaba al
  guardián a lo largo de varios fotogramas y nada cambiaba «en su sitio» en pleno vuelo -
  a 120 y 240 Hz un estroboscopio tras un vuelo leía C 11, un tablero de ajedrez
  31, un cuadrado 21, ninguno velado); el segundo atrapa lo que cambia con
  cada fotograma, que los fotogramas tomados con una sesentava de separación ven siempre en la
  misma fase (review 11: el parpadeo a la tasa de fotogramas leía C 75 a 75 Hz,
  25 a 120 - 120 en vuelo - 25 a 240, ninguno velado). Medido fotograma a
  fotograma sin mezclar, el guardián veía el detalle rápido que la mezcla calma y
  velaba la entrada ordinaria tres fotogramas de cada cuatro a 240 Hz. El velo se coloca sobre
  la imagen mostrada. Un cambio de tamaño que modifica la cuadrícula traslada el
  guardián a la nueva - el historial y el velo de cada celda desde la
  celda antigua más cercana, las transiciones de cada campo desde el campo antiguo más cercano
  - y un fotograma medido antes del cambio de tamaño se pasa a la nueva cuadrícula
  (review 11: empezando de nuevo, el guardián perdía su velo y lo que había
  visto; un estroboscopio con la ventana redimensionada cada 8 fotogramas a 240 Hz leía
  C 21, ninguno velado - ahora C 0).
- Donde el dibujo de egui cubre la mayor parte de una celda (el panel del visor), sus
  mitades superior e inferior también se miden, y para la regla de simultaneidad
  de abajo una celda cuenta como sus dos mitades: líneas de texto separadas 15 píxeles
  que se invierten al desplazarse una línea dejan el promedio de una celda de 16 píxeles casi
  donde estaba, pero hacen oscilar sus mitades (sobre la ciudad las mitades son el
  promedio de la celda, y el guardián cuenta como siempre). Tal celda tampoco se
  alinea con el movimiento de la vista: el panel no se mueve con la
  vista, y su texto desplazado mientras la cámara aún se asienta no es un
  movimiento que se pueda explicar.
- Cada celda se sigue con histéresis: una transición es una oscilación de 0,1
  o más cuyo extremo más oscuro está por debajo de 0,8 (o 20 en el valor de rojo).
- Un *campo* es un tercio de la imagen en cada dirección (una vista de 10° cuando la ciudad
  llena la pantalla), con un paso de un doceavo. Hace una transición, alternando con
  la última, cuando un cuarto de sus celdas hace una transición en una dirección
  a la vez (en 40 ms, como cuentan WCAG y el medidor) - haga lo que haga
  el resto del campo: un cuarto que se ilumina mientras otro cuarto
  se oscurece (un tablero de ajedrez que se invierte, dos mitades por turnos) es también una
  transición.
- Mientras la vista se mueve (un vuelo, un giro, un zoom: la ventana se lo dice al
  guardián), el cambio de una celda cuenta solo donde la imagen en movimiento no lo
  explica: cada campo de un fotograma anterior se desplaza para alinearse lo mejor posible con este,
  y una celda que cambió igual después del desplazamiento
  cambió en su sitio. El fotograma anterior es el último que tomó el guardián - una
  sesentava de segundo atrás por encima de 60 Hz (véase arriba); las imágenes de prueba en vuelo
  funcionan a 60, 120 y 240 Hz. Un estroboscopio, un cuadrado que destella, un patrón que se invierte
  tras un vuelo están en su sitio; la ciudad que pasa a toda velocidad no. Solo se alinea
  un desplazamiento - el caso sano, un giro o un paneo: un zoom no es un pase libre
  (hasta la review 9 también se probaba la imagen agrandada o reducida en torno a su centro,
  y una rueda girada a 240 fotogramas por segundo destellaba sin velo),
  y el dibujo de egui, que no se mueve con la vista, nunca se
  alinea.
- Mientras la vista está quieta, un campo también hace una transición cuando, en 100 ms, más
  de sus celdas giran en un sentido que en el otro en un cuarto del campo
  y su promedio oscila en ese sentido (un destello que se acumula a lo largo de unos fotogramas).
- Donde el dibujo de egui cubre un cuarto de un campo o más, dos de sus
  transiciones en un quinto de segundo le ponen el velo de inmediato
  (95 %): nada de lo que la ventana hace por sí sola la cambia dos veces tan
  rápido - sus cambios llegan separados medio segundo -, pero sí el
  contenido que salta bajo la rueda. La medida se lee uno o dos fotogramas
  más tarde, así que con un contenido que cambia en cada fotograma aún
  pasan algunas transiciones antes de que esté el velo; el texto de bloques
  macizos desplazado de forma uniforme también se vela.
- Mientras la rueda o un arrastre actúan sobre el dibujo de la ventana (no
  sobre la ciudad), un campo que este cubre recibe el velo en su primera
  transición.
- Una fusión empieza desde lo que el renderizador pintó por última vez: un
  fotograma que nunca se pinta (egui dispone una ventana dos veces cuando se
  abre por primera vez) no puede traer de vuelta una imagen anterior.
- Donde un campo ha hecho cuatro transiciones en el último segundo, el guardián
  coloca sobre él un velo de bordes suaves: la imagen allí se mezcla
  hacia su propio promedio lento (un tercio de segundo), un 85 % (un 95 % desde
  seis), atenuada como máximo un 40 % - nunca negra, la ciudad sigue a la vista - y
  retirada un segundo después de pasado el peligro. `AFM_GUARD_TRACE=1` imprime
  cada transición de campo.

## Medido

`tests/flash.rs` renderiza la ventana fotograma a fotograma y somete los fotogramas a
un medidor independiente (`tests/support/m11.rs`, de axross-amp: en cualquier
segundo, como máximo seis transiciones de un campo - un tercio de la imagen en
cada dirección - donde un cuarto de sus píxeles oscila 0,1 o más en luminancia en un
sentido en 40 ms; y el rojo saturado igual).

**Lo que muestra una pantalla.** Las pantallas reales se refrescan de 60 a 240 veces por segundo,
y el detalle fino que pasa se muestrea a esa tasa: a 30 fotogramas por
segundo un vuelo acelerado leía C 1 donde a 60 leía 31 (review 7). Así que la
imagen mostrada - velada o no - se somete al medidor a 60, 120 y
240 fotogramas por segundo, en la ventana predeterminada (1280 x 800), la más pequeña que
permite el programa (640 x 420) y la mitad de la pantalla de un portátil de 1366 x 768
(683 x 700), para un vuelo a gran altura sobre 200 000 archivos (W), un vuelo acelerado
(Shift+W), Q y Shift+E mantenidas, la rueda girada una muesca cada sesentava de segundo
y girada libremente (240 muescas por segundo, una y dos líneas por
muesca), un teletransporte cada 1,5 s -
y el recorrido de la demo (sus primeros 30 s,
ofrecido en el primer inicio) a 60, 120 y 240 en la ventana predeterminada y
a 60 en las dos pequeñas. El nivel de detalle adaptativo sigue un
tiempo de fotograma fijo en estas ejecuciones (uno lento, como el de un renderizador por software),
no el reloj de pared: la misma lectura en una máquina ocupada que en una ociosa. `tests/flash_ui.rs` añade los cambios propios de la ventana en las mismas nueve
configuraciones (N mantenida por escaneos blancos, H mantenida) y la entrada aleatoria a 240
Hz. Cada caso está dentro de la regla tal como se muestra (C como máximo seis):

| Escena | Ventana | 60 Hz | 120 Hz | 240 Hz |
|---|---|---|---|---|
| vuelo (W) | 1280 x 800 | C 0 | C 0 | C 0 |
| vuelo (W) | 640 x 420 | C 0 | C 0 | C 0 |
| vuelo (W) | 683 x 700 | C 0 | C 0 | C 0 |
| acelerado (Shift+W) | 1280 x 800 | C 0 | C 0 | C 0 |
| acelerado (Shift+W) | 640 x 420 | C 0 | C 0 | C 0 |
| acelerado (Shift+W) | 683 x 700 | C 0 | C 0 | C 0 |
| Q mantenida | 1280 x 800 | C 0 | C 0 | C 0 |
| Q mantenida | 640 x 420 | C 0 | C 0 | C 0 |
| Q mantenida | 683 x 700 | C 0 | C 0 | C 0 |
| Shift+E mantenida | 1280 x 800 | C 0 | C 0 | C 0 |
| Shift+E mantenida | 640 x 420 | C 0 | C 0 | C 0 |
| Shift+E mantenida | 683 x 700 | C 0 | C 0 | C 0 |
| la rueda | 1280 x 800 | C 0 | C 0 | C 0 |
| la rueda | 640 x 420 | C 0 | C 0 | C 0 |
| la rueda | 683 x 700 | C 0 | C 0 | C 0 |
| la rueda girada libremente (240 muescas/s) | 1280 x 800 | C 0 | C 0 | C 0 |
| la rueda girada libremente (240 muescas/s) | 640 x 420 | C 0 | C 0 | C 0 |
| la rueda girada libremente (240 muescas/s) | 683 x 700 | C 0 | C 0 | C 0 |
| lo mismo, dos líneas por muesca (480 líneas/s) | 1280 x 800 | C 0 | C 0 | C 0 |
| lo mismo, dos líneas por muesca (480 líneas/s) | 640 x 420 | C 0 | C 0 | C 0 |
| lo mismo, dos líneas por muesca (480 líneas/s) | 683 x 700 | C 0 | C 0 | C 0 |
| teletransportes | 1280 x 800 | C 1 | C 1 | C 1 |
| teletransportes | 640 x 420 | C 0 | C 0 | C 0 |
| teletransportes | 683 x 700 | C 1 | C 1 | C 1 |
| el recorrido de la demo | 1280 x 800 | C 1 | C 1 | C 1 |
| el recorrido de la demo | 640 x 420 | C 1 | C 1 | - |
| el recorrido de la demo | 683 x 700 | C 1 | - | - |

(C: el mayor número de transiciones de campo en cualquier segundo tal como se muestra; la regla permite
seis - cada caso lee uno como máximo (la ejecución de la review 10, en la que el guardián toma
el fotograma anterior a la mezcla de 60 Hz una vez cada sesentava de segundo; la de la review 9
leyó lo mismo). Antes de la review 9 la rueda girada libremente leía a 240 Hz C 6 en la
ventana más pequeña y C 11 en la de media pantalla, dos líneas por muesca C 10
en ambas, la rueda a la tasa del proyecto C 3, el recorrido a 240 Hz entre
uno y cinco; ahora uno como máximo, la rueda cero. Nada se veló en
ninguna de estas ejecuciones: el calmado mantiene la imagen dentro de la regla, el
guardián se queda fuera. La ronda completa del recorrido (56 s, los pasos de la máquina y
también el vuelo libre) a 120 Hz en la ventana más pequeña lee uno. Antes
del calmado, la review 7 leyó a 60 Hz: un vuelo acelerado 31, Q mantenida 19 - 30
en la ventana más pequeña - el recorrido 12.)

Las mismas escenas a 30 fotogramas por segundo (con 20 000, 200 000 y, con
`AFM_BIG=1`, 2 millones de archivos; también a 60 en la ventana más pequeña), la
órbita arrastrada 90° por segundo, Home, el ratón lanzado de un lado a otro (120° por segundo,
dando la vuelta cada 0,3 s, con un cabeceo), un vuelo al siguiente resultado, las alturas
crecidas a tamaño real y de vuelta y los colores cambiados dos veces por segundo
(y P mantenida: un cambio cada 0,15 s, limitado a dos por segundo) se miden también
tal como se muestran y no deben velarse donde la imagen sin proteger está dentro
de la regla. Un vuelo conserva al menos la mitad de la luz promedio y un 40 % del
contraste de la misma vista parada (su destello fino cambiado por
su luz promedio: unos 0,6 y 0,5 en la prueba).

**Las pruebas propias del guardián.** Una imagen que destella a propósito a 7,5 Hz
debe ser atrapada. Las imágenes de prueba que destellan (`test_picture` en post.wgsl)
recorren toda la canalización a 60 fotogramas por segundo en la ventana más pequeña,
cada una vista por el medidor sin el guardián y mantenida dentro de la regla
con él: tableros de ajedrez que se invierten con 2 a 24 casillas de lado (320 a 27
píxeles) a 4 a 30 Hz, dos mitades por turnos, un cuadrado, toda la imagen a
4 y 20 Hz, rojo saturado, un estroboscopio de media intensidad - y un estroboscopio, un cuadrado
y un tablero de ajedrez tras un vuelo acelerado. Un tablero de ajedrez de
celdas sueltas de 16 píxeles que se invierte a 7,5 Hz se atrapa en la cuadrícula de la ventana predeterminada (80 x 50 celdas), como en la más pequeña.

**Shimmer.** `tests/shimmer.rs` se lanza en picada sobre 200 000 archivos a 1920 x
1080 con cuatro muestras por píxel (OpenGL, la API del propietario) y cuenta los
píxeles de la vista debajo que se iluminan y vuelven (o se oscurecen y vuelven)
en dos fotogramas: a 120 fotogramas por segundo un 1,32 % de ellos un fotograma antes del
calmado, un 0,04 % después (las celdas de 8 x 8 que lo hacen: 9 601 y 25); a
240, un 0,14 % y un 0,005 % (1 966 y 33 celdas).

**La lectura estricta por píxel.** La P del medidor - la parte de un campo
cuyos píxeles oscilan cada uno más de seis veces en algún segundo, no al
mismo tiempo - cuenta un píxel por el que pasan a menudo ventanas iluminadas, sin destello del campo; se informa, no se mantiene (C, la lectura simultánea de la regla, se
mantiene). Durante el recorrido leía de 0,73 a 0,92 antes del calmado; ahora 0,02
a 30 fotogramas por segundo y de 0,1 a 0,44 a 60 a 240.

## Los diseños

Datastream (un ciberespacio de película de los 90) y Lightgrid (una cuadrícula de neón) son aquello para lo que
son conocidos el texto brillante, los flujos que se desplazan, las líneas de neón y el vuelo rápido
a la hora de provocar destellos - así que cada uno se dibuja para cumplir la regla sin el guardián, y
se mide así; el guardián es la red de seguridad, no el diseño.

- **Grandes áreas oscuras, luz solo en líneas finas.** Las caras, suelos, mar
  y cielo de ambos permanecen oscuros (su luz promedio, unos pocos por ciento de blanco); las
  partes brillantes son líneas de un píxel o dos - bordes, la cuadrícula, los puntos de un
  glifo - a las que el calmado anterior cede su luz promedio donde
  pasan a toda velocidad (según su separación en la pantalla, como las ventanas). Un
  giro o un vuelo no puede entonces hacer oscilar un cuarto de un campo en los 0,1 del
  medidor de una vez.
- **Texto sin franjas.** Las líneas de texto de Datastream se dibujan como
  glifos solo donde un glifo tiene al menos cinco píxeles de ancho y una fila siete
  píxeles de alto en la pantalla; más pequeña, una fila es su luz promedio, una banda
  suave con un cuarto de su luz modulado, y las filas de menos de dieciséis
  píxeles ceden al promedio de la cara tanto más cuanto más pequeñas son (desde
  cuatro píxeles, solo el promedio) - nunca franjas de alto contraste. Las filas
  y puntos que pasan a más de un pase y medio por segundo ceden
  al promedio de la cara y de la fila. Un glifo cambia celda a
  celda cada pocos segundos; nada se desplaza deprisa.
- **Flujos lentos.** Un flujo de luz sube por unas pocas columnas de texto,
  la altura de una torre en 15 a 40 segundos: en un mismo lugar pasa
  una vez cada 20 a 55 segundos, su luz crece y mengua a lo largo de
  un segundo o más; se desvanece donde la cara pasa a toda velocidad. Los flujos del cielo
  son líneas tenues (unos pocos por ciento de la luz de la lluvia) cuyos pulsos suben
  una vez cada medio minuto o más, calmados en un giro por su separación.
- **Neón sin estroboscopio.** La cuadrícula de Lightgrid, sus bandas trazadas y los bordes de los tejados
  están quietos; nada en él parpadea ni pulsa. La cuadrícula del suelo
  cede a su promedio donde sus líneas pasan a toda velocidad (un vuelo bajo), las
  líneas trazadas como los bordes.
- **Vuelos suaves.** El vuelo curvo es la longitud del vuelo clásico
  por 1,3 (Datastream) o 1,2 (Lightgrid), con arranque y frenado suaves; la
  vista gira como la del vuelo clásico y se inclina hacia la curva en
  la mitad de su giro (en el vuelo de una prueba, menos de 60° por segundo en total),
  y se alabea como máximo 8° o 6°, cambiando el alabeo menos de 15° por segundo y
  nivelado en ambos extremos; el cambio del alabeo cuenta en el giro de la vista, así que el
  calmado y la mezcla del movimiento lo siguen. «Reducir el movimiento» vuela al modo
  clásico, sin alabeo.
- **Un cambio no es un corte.** El diseño antiguo y el nuevo se dibujan y se mezclan
  a lo largo de 1,2 s (los colores de los edificios se transforman, el fundido de egui), un
  cambio a la vez: un diseño pedido cada 0,15 s cambia la imagen
  una vez cada 1,2 s como máximo.

Medido como el uso ordinario de arriba (las mismas ocho escenas - vuelo,
vuelo acelerado, Q y Shift+E mantenidas, la rueda de tres maneras, teletransportes -
sobre 200 000 archivos) más un vuelo hasta los resultados de la búsqueda (curvo, con alabeo,
uno cada 3 s) y el diseño cambiado cada 0,15 s, en las tres
ventanas a 60, 120 y 240 Hz con el guardián **apagado** (`tests/flash.rs`,
`datastream_at_*`, `lightgrid_at_*`); el detalle bajo (una muestra por
píxel) en la ventana más pequeña a 60 y 240 Hz (`*_low_detail_at_*`);
el guardián encendido en la ventana más pequeña a 60, 120 y 240 Hz y en la de
media pantalla a 60 Hz (`*_guarded_at_*`); el recorrido de la demo (sus primeros 30 s) en cada diseño en la
ventana más pequeña a 60 Hz, guardián apagado. La peor C de todas las escenas
de una ejecución (la regla permite seis), nada velado en ninguna ejecución con guardián:

Guardián apagado:

| Diseño | Ventana | 60 Hz | 120 Hz | 240 Hz |
|---|---|---|---|---|
| Datastream | 1280 x 800 | C 0 | C 0 | C 0 * |
| Datastream | 640 x 420 | C 0 | C 0 | C 0 |
| Datastream | 683 x 700 | C 0 | C 0 | C 0 |
| Lightgrid | 1280 x 800 | C 1 | C 1 | C 0 * |
| Lightgrid | 640 x 420 | C 0 | C 0 | C 0 |
| Lightgrid | 683 x 700 | C 0 | C 0 | C 0 |
| Datastream, detalle bajo | 640 x 420 | C 0 | - | C 0 |
| Lightgrid, detalle bajo | 640 x 420 | C 0 | - | C 0 |
| el recorrido de la demo, Datastream | 640 x 420 | C 0 | - | - |
| el recorrido de la demo, Lightgrid | 640 x 420 | C 0 | - | - |

Guardián encendido (nada velado):

| Diseño | Ventana | 60 Hz | 120 Hz | 240 Hz |
|---|---|---|---|---|
| Datastream | 640 x 420 | C 0 | C 0 | C 0 |
| Datastream | 683 x 700 | C 0 | - | - |
| Lightgrid | 640 x 420 | C 0 | C 0 | C 0 |
| Lightgrid | 683 x 700 | C 0 | - | - |

Los dos unos son un teletransporte en la ventana predeterminada (la ciudad cortada a
otro distrito), como los teletransportes de Matrix leen uno allí. Cada escena
lee cero por lo demás - el vuelo, el cambio, el vuelo acelerado
y los giros incluidos - y nada se veló, así que con el guardián encendido la
imagen es la medida sin él. (*) En la ventana predeterminada a 240
Hz cada escena se midió durante un segundo (`AFM_RATES_SECONDS=1`, tras el
segundo habitual para asentarse) en lugar de tres: la memoria del medidor para 240
fotogramas por segundo a 1280 x 800 es más de lo que permitía el sandbox en el que se hizo
la ejecución (8 GiB para varios agentes); la CI ejecuta los tres segundos. La ejecución
se hizo en esta rama en los commits de los diseños y de su detalle
bajo (las filas anteriores al cambio del detalle bajo, con una compilación sin él -
el cambio toca el detalle completo solo en el orden en que se suma la luz de dos cuadrículas), en lavapipe, perfil
de prueba, cada escena un proceso propio donde la memoria del medidor
lo exigía.

## Movimiento intenso: fuera de la garantía

*Ajustes › Movimiento intenso* (desactivado por defecto) es para quienes quieren el
destello completo de la ciudad en vuelo: el calmado del detalle fino según su velocidad
está apagado, los nombres conservan su luz al pasar a toda velocidad, la imagen no se
mezcla con su promedio lento en movimiento, Q y E giran 80° por segundo (140°
con Shift) y el zoom de la órbita va muesca a muesca. Eso es lo que midió la review
7 antes del calmado: a 60 fotogramas por segundo y más, el movimiento
rápido sobre una ciudad densa lee por encima de la regla según el medidor (un vuelo
acelerado C 31, Q mantenida 19 a 60 Hz). **El movimiento intenso queda fuera de la
garantía declarada.** Solo se activa después de confirmar un aviso de fotosensibilidad
(una prueba comprueba que la casilla por sí sola no lo activa),
se guarda en los ajustes como cualquier otro, y *Reducir el movimiento* lo anula
(una prueba). El guardián sigue activo: con movimiento intenso una prueba comprueba que
sigue atrapando y velando, dentro de la regla, tableros de ajedrez que se invierten, dos
mitades por turnos, toda la imagen y un cuadrado que destella - quietos y
tras un vuelo acelerado. Lo que el guardián no vela - el detalle denso
que pasa a toda velocidad, que por diseño toma por movimiento - es lo que deja pasar el movimiento
intenso.

## En VR

`--vr` (la característica `vr`, desactivada por defecto; src/vr/) muestra la ciudad en un visor. La imagen de un visor cubre unos cien grados en cada dirección, en
dos ojos, a 72 a 120 fotogramas por segundo, y la cabeza nunca está quieta:
el guardián de la ventana tal cual juzgaría un tercio de una imagen de 100 grados
como un campo - mucho más que el campo de 10 grados al que se refiere la regla. Así que en VR
el mismo guardián (`src/flash.rs`, los mismos umbrales, histéresis, el
cuarto de un campo a la vez, el velo a cuatro transiciones en un
segundo) funciona en otra cuadrícula, `src/vr/guard.rs`:

- **Un campo son 10 grados en cada dirección, esté donde esté.** La imagen se
  mide en una cuadrícula de los ángulos propios de la cabeza, un grado por celda, sobre
  todo lo que ve cualquiera de los ojos (`src/vr/angular.rs`, `src/vr/measure.wgsl`); un
  campo son diez celdas en cada dirección, con un paso de dos.
- **Se miden ambos ojos.** La imagen mostrada de cada ojo se mide en la
  misma cuadrícula, y cada uno tiene un guardián propio; una celda que un ojo no
  ve toma la medida del otro ojo. Un campo que hace una transición en cualquiera de los ojos
  cuenta.
- **Un velo, el mismo en ambos ojos.** El velo es el mayor de los de los dos
  guardianes y se coloca en cada ojo en los mismos ángulos de la cabeza - un
  velo en un solo ojo pondría los ojos uno contra otro.
- **El velo va con el mundo.** Los guardianes mantienen su velo en las
  celdas de la cabeza; el velo hecho antes se lleva también con el mundo a medida que
  la cabeza gira (leído donde esa parte del mundo estaba un fotograma antes,
  entre sus celdas, desvaneciéndose en dos segundos como se desvanece un velo) y se coloca el mayor de los dos. Con la cabeza mirando alrededor, un
  velo fijado a la cabeza se alejaba de una mancha de 16 grados de ancho que destellaba en el
  mundo y mostraba sus bordes: C 6 - 7 en el mundo con el velo puesto, ahora
  C 3 - 5. Solo más velo, nunca menos. Mientras la cabeza gira, el velo colocado
  llega también medio campo (5 grados) más allá de lo que
  velan los guardianes (la tabla de abajo, un destello del tamaño de un campo).
- **El desplazamiento de la cabeza cuenta como movimiento de la vista.** El giro de la cabeza se
  conoce con exactitud; su desplazamiento - un paso, una inclinación, desde 0,2 m/s - no (el
  paralaje de los edificios cercanos no tiene un único desplazamiento), así que cuenta como
  movimiento de la vista, como un vuelo: entonces solo cuenta lo que cambia en su sitio en el mismo
  momento (confirmación de la review 12, L-1: un jugador balanceándose
  0,3 m a 0,5 Hz a lo largo del guion, hasta 0,94 m/s, fue velado 35
  veces, en 284 de 895 fotogramas, mientras el medidor leía C 3; ahora 5 veces -
  cada velo sigue mantenido un segundo y desvaneciéndose en dos, así que en 283 fotogramas:
  `walking_about_is_calm`, C 3 - 4). El resto - el paralaje de los edificios cercanos
  cambiando un cuarto de un campo a la vez - es el lado seguro del guardián; con qué
  frecuencia lo ve un jugador a escala de habitación hace falta un visor para saberlo. Los destellos en vuelo
  se mantienen como antes (las tablas de abajo).
- **El giro de la cabeza se conoce con exactitud.** El guardián sabe por la pose de
  la cabeza (y el giro del lugar donde está el jugador) dónde estaba la imagen de cada celda
  en el fotograma anterior, y distingue un cambio respecto a eso, no
  respecto a un desplazamiento que tendría que adivinar: el mundo girando en la imagen
  al girar la cabeza no cambia nada en su sitio; un estroboscopio en el mundo, un
  patrón que se invierte, sí - haga lo que haga la cabeza. El velo, hecho a partir de
  un fotograma medido uno o dos fotogramas antes, se gira con la cabeza hacia donde
  está ahora esa parte del mundo.
- **Cada fotograma, a la tasa del visor.** No hay una pantalla de 60 Hz que
  la sustituya: el guardián toma cada fotograma a 72 a 144 Hz, y sus
  40 ms de «a la vez» se cuentan a esa tasa. La mezcla de 60 Hz de la ventana
  está apagada (mezclada contra el movimiento de la cabeza emborronaría el
  mundo), y también la mezcla del movimiento con el promedio lento.
- **Una oscilación se juzga contra el fotograma de su extremo.** Una transición es
  una celda que oscila de vuelta 0,1 desde su último extremo; si ocurrió
  en su sitio - y no el giro de la cabeza barriendo el mundo por la celda - se
  juzgaba solo contra el último fotograma, y un destello que sube a lo largo de varios
  fotogramas cambia una celda demasiado poco de un fotograma al siguiente para eso:
  con la cabeza moviéndose, una senoide de 4 Hz, un triángulo de 4 Hz o una onda cuadrada de 5 Hz
  con flancos de 9 fotogramas de largo (C 8 - 10) nunca se velaba a 80 - 144 Hz
  (review 12, H-1; contra un fotograma fijo 40 ms atrás, una oscilación que se invertía en
  aproximadamente la mitad de ese tiempo aún se colaba a algunas tasas). El guardián
  conserva ahora sus últimos 40 fotogramas (un cuarto de segundo a 144 Hz) y el
  giro de la cabeza en cada uno, y juzga una oscilación contra el fotograma del extremo
  del que oscilaba, leído donde estaba entonces la imagen de la celda (una oscilación más lenta:
  contra el fotograma más antiguo conservado), menos la holgura de leer entre
  celdas - y contra el fotograma 40 ms atrás, como antes contra el último.
  Es solo más estricto: lo que contaba antes cuenta.
- **Falla en cerrado.** El guardián funciona en un hilo propio tras
  una cola de dos medidas (una tercera se fusiona con la segunda: su tiempo
  sumado, su movimiento conservado). Quedarse atrás - una medida fusionada, el anillo de medidas de la GPU
  lleno, ningún velo hecho durante una décima de segundo mientras
  las medidas esperan - vela toda la imagen (mantenida en su promedio lento,
  95 %) hasta que el guardián se mantiene al día durante un segundo, y lo dice; el
  hilo del guardián desaparecido (un pánico) vela toda la imagen, lo dice y termina
  VR. Los fotogramas no medidos y las medidas fusionadas se cuentan y se dicen al
  final de una sesión (review 12, H-4: fallaba en abierto - la imagen
  sin velar el resto de una sesión, en silencio). Un guardián atrapado en un bucle
  - ninguna medida tomada durante dos segundos mientras las hay esperando - se da por desaparecido:
  toda la imagen velada, dicho, VR terminado; la salida del programa espera
  como máximo un segundo al hilo del guardián y luego lo deja (confirmación de la review 12,
  L-2: un hilo colgado retenía la salida para siempre). Ambos casos, y el
  guardián atrasado y de nuevo bien, se comprueban sin cabeza
  (`a_guard_behind_veils_the_whole_picture_until_it_keeps_up`,
  `a_hung_guard_ends_vr_and_never_holds_up_the_exit`). Su coste por fotograma en el
  campo de visión de un visor (108 x 100 celdas, ambos ojos, una quinta parte de ellas
  oscilando en cada fotograma): 4,7 ms en la compilación de las pruebas en un host ocupado de 4 CPU,
  antes 8 - 10,6 ms - los recuentos de cada campo se leen ahora de sumas sobre la
  cuadrícula hechas una vez por fotograma, no se cuentan sobre sus cien celdas
  (`the_guard_s_cost_a_frame_at_a_headset_s_field_of_view`).
- **Un hueco de seguimiento mantiene la última pose.** Un fotograma cuya posición de la cabeza (o
  pose completa) el runtime marca como no válida se terminaba sin imagen: toda la
  vista en blanco de golpe, fuera de todo reloj y sin medir (review 12,
  H-3). Ahora se mantiene la última posición válida con la cabeza girada
  como está, o la última pose entera; tal fotograma se dibuja y se mide como cualquier
  otro.
- **Nada se dibuja después de él.** Los paneles (inspector, búsqueda, visor,
  comodidad) son egui dibujado en una textura y mostrado en un quad en el mundo,
  en la imagen de cada ojo antes de que el guardián la mida; el rayo del puntero,
  el anillo del teletransporte, la viñeta de comodidad y el parpadeo están también en ella.
  Ninguna capa del compositor se coloca sobre la imagen después del guardián.
- **Movimiento como lo necesita un visor.** Los teletransportes y los giros por pasos (45 grados)
  son cortes, juntos como máximo dos veces por segundo; no hay warp (ensanchar
  la vista de un ojo rompería la imagen estéreo). El parpadeo opcional
  solo atenúa, como máximo una quinta parte, en 0,3 s. El vuelo suave y los giros suaves son
  opcionales, con una viñeta de túnel que crece con la velocidad y el giro
  en los ángulos de la cabeza, que entra en 0,15 s y sale en 0,4 s. Los
  cambios del panel en su conjunto (una pestaña, mostrada u oculta) se funden en
  0,3 s, como máximo dos veces por segundo; el stick lo desplaza como máximo unas ocho
  líneas por segundo; mientras no se le pide nada (ningún puntero sobre él), su
  contenido cambia como máximo dos veces por segundo - el reloj propio de la ventana - incluido lo
  que el programa cambia en él (los recuentos de un recorrido, una línea dicha), y
  lo que fuera a ir y venir más rápido (una disposición que salta entre dos
  tamaños). El movimiento intenso no se ofrece en VR.
- **El impulso del vuelo suave solo con la viñeta.** Medido en VR (Matrix,
  la cabeza quieta, sin viñeta): los 12 m/s del stick leen C 0 en la
  pantalla, 25 m/s C 6 - 7, los 48 m/s con impulso C 10 - 13 - los bordes de la ciudad
  barridos por los bordes de la vista, donde las mezclas de 60 Hz y de movimiento de la ventana
  lo habrían calmado. Con la viñeta al máximo, como la de la pestaña de comodidad
  desde 18 m/s, 25 m/s lee C 0 y 48 m/s C 1 - 3. Así que con la
  viñeta apagada el vuelo se queda en 12 m/s: el impulso la necesita.
- **Los diseños** (Datastream, Lightgrid) se ofrecen en VR, medidos allí como
  abajo - cada uno a 72, 90 y 120 Hz, guardián apagado y encendido, en detalle completo
  y bajo.
- **El programa entero.** El visor maneja el propio núcleo de la ventana: cada
  isla, el inspector, la búsqueda, el visor, en el panel - todo ello
  dentro de la imagen que mide el guardián.

- **El velo, al máximo desde el primero.** En la ventana el velo
  es del 85 % desde cuatro transiciones en un segundo y del 95 % desde seis; en VR es
  del 95 % desde la primera (los niveles de la ventana escalados, los bordes suaves con ellos):
  el 85 % dejaba un residuo de un estroboscopio bajo una cabeza que gira oscilando 0,1.

**Medido.** `tests/vr_flash.rs` hace la imagen de cada ojo a partir de un mundo mientras
la cabeza se mueve, la mide como la GPU (la referencia de CPU de
`measure.wgsl`) dos fotogramas tarde, coloca el velo en cada ojo como lo coloca post.wgsl,
y somete las imágenes mostradas al medidor independiente
(`tests/support/m11.rs`; campos de 10 grados, con un paso de un cuarto), a
72, 90 y 120 fotogramas por segundo, leídas dos veces: **en la pantalla** (los
píxeles de cada ojo donde están) y **en el mundo** (la imagen de cada ojo leída en
direcciones fijas del mundo, una ventana de 24 grados mantenida a la vista - lo que ve un
ojo fijo en el mundo al girar la cabeza). Con la cabeza quieta,
las dos son iguales y se mantiene la de la pantalla; con la cabeza moviéndose
se mantiene la del mundo - el propio movimiento de la cabeza barre el mundo por la
pantalla, lo que ningún guardián de destellos calma - y la de la pantalla se indica.
Cada imagen de prueba lee por encima de la regla sin el guardián:

| Escena (ambos ojos igual) | sin proteger | protegido, pantalla | protegido, mundo |
|---|---|---|---|
| todo el mundo destellando a 7,5 Hz, cabeza quieta | C 15 | C 3 | C 3 |
| lo mismo, la cabeza mirando alrededor (8 grados en cada dirección, 1,5 Hz, un cabeceo) | C 16 | C 4 | C 3 |
| un tablero de ajedrez de casillas de 4 grados que se invierte a 6 Hz, cabeza quieta | C 12 | C 3 | C 3 |
| lo mismo, la cabeza mirando alrededor | C 21 - 23 (mundo 12) | C 6 - 7 | C 4 - 5 |
| rojo saturado destellando a 8 Hz | C 16, rojo 16 | C 1, rojo 1 | C 1, rojo 1 |
| un destello que solo ve el ojo derecho | C 14 (derecho) | C 3 | - |
| la cabeza sacudida (hasta unos 250 grados por segundo) sobre barras quietas | C 24 - 26 | nunca velado | C 0 |

Lo mismo a cada una de 72, 90 y 120 Hz. Los velos de los ojos difieren como máximo
0,05 en los mismos ángulos. La última fila es el límite de la lectura de la pantalla:
las barras de alto contraste barridas por un giro rápido de la cabeza leen muy
por encima de la regla en la pantalla, en cualquier programa de VR; nada cambia
en el mundo, el guardián no lo vela, y un ojo fijo en el mundo lo ve
quieto. La ciudad calma su propio detalle fino según la rapidez con que gira la vista,
incluido el giro de la cabeza (`Globals::flow`) - en VR seguido de inmediato al
girar la cabeza y soltado a lo largo de un segundo (una cabeza que mira alrededor acelera y
frena tres veces por segundo; seguido como la ventana sigue una tecla mantenida,
el calmado iba y venía con ella, la lluvia se atenuaba y volvía en su sitio,
y el guardián la velaba). `tests/vr_gpu.rs` dibuja una ciudad de 3 000
archivos para dos ojos con el modo VR del renderizador en el Vulkan por software de Mesa
(176 x 176 píxeles por ojo) - el panel en la imagen, cada fotograma
medido en la GPU (su medida comprobada contra la referencia de CPU), el
velo del guardián colocado en ambos ojos - y lo somete al medidor a 72, 90 y
120 Hz:

| Escena | pantalla | mundo | velado |
|---|---|---|---|
| la ciudad, cabeza quieta | C 0 | C 0 | nunca |
| la ciudad, la cabeza mirando alrededor | C 17 - 22 | C 0 | nunca |
| la ciudad, la cabeza girando 45 grados por segundo | C 16 - 19 | C 0 | nunca |
| la imagen de prueba del renderizador destellando toda la vista a 7,5 Hz, cabeza quieta (sin proteger C 15) | C 3 | - | atrapado |

Las lecturas de la pantalla con la cabeza moviéndose son el propio barrido de la cabeza de
la ciudad por la pantalla (la ventana calma un giro de su vista con sus
mezclas de 60 Hz y de movimiento, ambas apagadas en VR: mezcladas contra la cabeza
emborronarían el mundo).

Destellos que suben a lo largo de varios fotogramas (review 12, H-1), a cada una de 72,
80, 90, 120 y 144 Hz - la lectura del mundo mantenida, el guardián activado en
cada ejecución:

| Escena (0,03 <-> 0,7, lineal) | cabeza | sin proteger (mundo) | protegido (mundo) | antes |
|---|---|---|---|---|
| una senoide de 4 Hz, toda la vista | mirando alrededor; 6 y 30 grados por segundo; en vuelo | C 8 - 9 | C 3 | C 8, nunca velado desde 80 Hz |
| un triángulo de 4 Hz, toda la vista | lo mismo, y en vuelo mirando alrededor | C 8 | C 3 | C 8, nunca velado |
| una onda cuadrada de 5 Hz, flancos de 9 fotogramas de largo | mirando alrededor; 6 y 30 grados por segundo; en vuelo | C 10 - 11 | C 3 | C 7 a 72 Hz, C 10 nunca velado desde 90 Hz |
| senoide, triángulo, cuadrada con flancos en una mancha de 16 grados de ancho al frente | mirando alrededor | C 8 - 10 | C 3 - 5 | (una senoide de 5 Hz) C 5 a 72 - 90 Hz, C 10 nunca velado a 120 Hz |
| senoide y triángulo, una medida de cada dos descartada (el anillo lleno) | mirando alrededor | C 8 | C 3 | - |

(`tests/vr_flash.rs`: `a_slow_rising_*`, `slow_rising_flashes_*`,
`a_square_with_ramped_edges_*`. La pantalla de la mancha lee C 11 - 13 con
la cabeza mirando alrededor - su propio barrido de los bordes de la mancha por la
pantalla, como lo lee la cabeza sacudida sobre barras quietas.)

Un destello cuadrado del tamaño de un campo - una mancha de 10 grados de ancho, medio
campo fuera de la cuadrícula de campos - con la cabeza mirando alrededor (confirmación de la review 12,
L-5), a cada una de 72, 80, 90, 120 y 144 Hz, la lectura del mundo, el peor ojo:

| Cuadrado | sin proteger | protegido | antes |
|---|---|---|---|
| 2,9 Hz | C 6 | C 5; C 7 en un ojo a 80 Hz | C 5 |
| 3,0 Hz | C 6 - 7 | C 5 | C 7 |
| 3,3 Hz | C 7 | C 3 - 5 | C 5 |
| 4 Hz | C 8 - 9 | C 3 - 5 | C 5 - 6 |
| 5 Hz | C 10 - 11 | C 3 - 5 | C 5 |

Los bordes del destello, barridos por la cabeza a través de la cuadrícula de campos, parpadeaban
junto a los campos que llenaba: mientras la cabeza gira el velo llega ahora
medio campo más allá de lo que velan los guardianes (solo más velo; el
velo llevado con el mundo es el propio de los guardianes, nunca crecido fotograma a
fotograma). El cuadrado de 2,9 Hz está por debajo de tres destellos por segundo - dentro de WCAG
mismo, C 6 sin proteger como máximo - y el guardián lo vela desde su cuarta
transición en un segundo: la llegada del velo en mitad de una mitad
brillante es un cambio más de la imagen, y la ventana de un segundo
del medidor lo cuenta con los seis propios del destello en un ojo a una tasa. La
prueba mantiene 3 Hz y más dentro de la regla y 2,9 Hz a no más que la lectura propia del
destello y uno (`a_flash_the_size_of_a_field_is_held_while_the_head_looks_about`);
es la única lectura por encima de 6 con el guardián encendido en las pruebas de VR, y una
imagen que pasa WCAG sin el guardián.

**Los diseños en VR.** `tests/vr_gpu.rs`
(`the_designs_in_vr_keep_the_rule_at_72_90_and_120_hz`) dibuja la misma
ciudad en cada diseño para dos ojos a 72, 90 y 120 Hz, en detalle completo y
en el detalle bajo (el predeterminado de un visor), la cabeza quieta, mirando alrededor,
girando 45 grados por segundo y volando por la ciudad hacia delante y hacia abajo -
a los 12 m/s del stick sin viñeta (lo más que es un vuelo sin ella)
y acelerado a 48 m/s con la viñeta al máximo (como la de la pestaña de comodidad
desde 18 m/s; el impulso la necesita). Cada uno con el guardián encendido; nunca actuó, así que su velo fue cero en todas partes y la imagen es la
sin proteger (una ejecución en la que actúa también se lee sin proteger). El peor ojo,
sobre las tres tasas y ambos detalles:

| Diseño | quieta (pantalla) | mirando alrededor (pantalla / mundo) | girando (pantalla / mundo) | 12 m/s, sin viñeta (pantalla) | 48 m/s, viñeta (pantalla) | velado |
|---|---|---|---|---|---|---|
| Matrix | C 0 | C 19 - 22 / C 0 | C 17 - 19 / C 0 | C 0 | C 2 - 3 | nunca |
| Datastream | C 0 | C 16 - 21 / C 0 | C 17 / C 0 | C 0 | C 1 | nunca |
| Lightgrid | C 0 | C 15 - 23 / C 0 | C 16 - 19 / C 0 | C 0 | C 2 - 4 | nunca |

Mantenido: la pantalla con la cabeza quieta y en ambos vuelos, el mundo con
la cabeza mirando alrededor - como para Matrix arriba; las lecturas de la pantalla con la
cabeza moviéndose son su propio barrido. Así que los diseños se ofrecen en VR.

**El programa entero en VR.** `the_whole_program_in_vr_scripted_is_calm`
ejecuta los fotogramas que dibuja `--vr` - el núcleo de la ventana con su
isla recorrida y dispuesta en sus hilos, el panel, el guardián sobre su medida de ambos
ojos - sin cabeza en imágenes propias de la prueba a 90 Hz, la cabeza mantenida
(balanceándose como lo hace el visor simulado de Monado), un guion de jugador de 17
pasos separados 50 fotogramas: la isla vista entera, un teletransporte, el inspector,
una búsqueda y su siguiente resultado, las alturas cambiadas, los colores cambiados, la
leyenda, un lugar guardado, Home, el lugar visitado, el mapa señalado, el
mundo desde arriba, una isla encuadrada, el menú Teletransporte, bloom apagado y encendido en los
Ajustes - ocho cortes. **C 2 en cada ojo en la pantalla, nunca
velado, en el guion** (a lo loco - las alturas cambiadas de golpe justo después del mundo desde arriba,
una y otra vez - el guardián vela, por el lado seguro, mientras el medidor lee C 4:
dentro). `the_window_s_tools_in_vr` añade una carpeta en las Fuentes, muestra un
archivo en el gestor de archivos del PC (registrado, no iniciado), confirma el movimiento
intenso y abre las pestañas Teletransporte, Fuentes y Ajustes con las
ventanas de la ventana en el panel: C 2, nunca velado. La CI ejecuta los 17 pasos
por el visor simulado de Monado (`--vr --script`) y exige cada fotograma
dibujado y medido y cada paso dado. Sus ojos son de 102 x 102 píxeles
sobre 90 grados - aproximadamente un píxel por grado, una décima parte de la de cualquier visor - y
allí el guardián actúa de 13 a 16 veces por ejecución, cada vez en el pilar de luz de un resultado de la búsqueda
(la luz de la celda velada 0,6 - 0,85, cambiando 0,1 - 0,17
mientras la cabeza deriva una décima de grado por fotograma): con una celda de
un píxel, no puede alinear el borde nítido del pilar con el movimiento de la cabeza
y vela por el lado seguro. La CI comunica estas actuaciones como avisos - ningún
medidor de ese runtime puede leer las imágenes de forma independiente - y las
acota: más de 20 actuaciones o 200 fotogramas velados en una ejecución la hacen fallar (13
y 137 en el momento de la review 12), igual que la desaparición del hilo del guardián. La
sesión ejecuta el guardián en un hilo propio, como lo hace un visor; el guion sin cabeza
se comprueba también así
(`the_whole_program_in_vr_on_the_guard_s_thread_is_calm`), y con el
hilo matado a mitad del guion (`a_guard_gone_veils_the_whole_picture_and_ends_vr`)
y con el seguimiento parpadeando (`tracking_gaps_hold_the_last_pose_and_stay_calm`). La regla de destellos se mantiene donde el medidor las lee - las
ejecuciones sin cabeza de arriba, a 72 a 120 Hz y 1,8 píxeles por grado o más,
y al tamaño propio de Monado, campo y 20 Hz (allí nunca velado, C 2).

Tres cosas que encontró la ejecución del programa entero y que se cambiaron en su
causa (el guardián sin cambios) - y, tras la confirmación de la review 12, dos
más:

- **Los pilares de la búsqueda cambian con calma.** Cada tecla escrita en el teclado del panel
  reemplazaba la búsqueda: cada pilar de luz se apagaba de golpe y
  volvía al encontrarse resultados - escrito a 4,5 teclas por segundo, sin proteger C
  4 / 6 y 284 actuaciones (L-4). En un visor los pilares cambian ahora
  como máximo dos veces por segundo, y los de una búsqueda nueva ocupan el lugar de los antiguos solo
  cuando ha encontrado algo o ha terminado: nunca velado, C 3
  (`typing_a_search_is_calm`).
- **La escala de la ciudad en el reloj del aspecto.** Un recorrido que hace crecer el archivo más grande de una isla
  recoloca toda la ciudad de golpe cuando la escala se mueve
  (tamaño real, logarítmica); en un visor ese cambio espera ahora su turno en el
  reloj del aspecto, como todo cambio de las alturas (I-3).

- **Las alturas cambian de golpe en un visor.** En la ventana un cambio
  de las alturas (B) o de la escala propia de cada isla hace crecer y encoger los edificios en 1,2 s. En un visor
  el jugador está entre ellos: los edificios junto al ojo creciendo a su lado barrían sus bordes iluminados por
  la vista inferior - C 13 en la pantalla *con* el velo del guardián, 1688
  veces actuado. En un visor las nuevas alturas llegan ahora de golpe, un cambio
  de la imagen como un corte de teletransporte, en el reloj del aspecto (dos por segundo
  como máximo): C 2, nunca velado. Las alturas de la pestaña Ajustes y «cada
  isla con su propia escala» (y «Dimensionar los edificios por el espacio en disco») aún las hacían crecer en
  1,2 s, fuera del reloj del aspecto - C 12 - 14 (review 12, H-2); ahora van
  igual, comprobadas por el guion con las alturas cambiadas por la pestaña Ajustes
  (`the_whole_program_in_vr_with_the_settings_tab_is_calm`).
- **El panel se filtra sobre su huella.** Una barra de desplazamiento que aparecía y
  desaparecía cambiaba la disposición del panel un fotograma sí y otro no (texto parpadeando a
  la mitad de la tasa de fotogramas), y la textura del panel mostrada más pequeña que ella misma
  (un ojo de baja resolución, el detalle bajo, un panel lejano) tomaba un téxel
  de una letra aquí y otro allá cuando la cabeza se movía un milímetro:
  parpadeo fino como un píxel, más fino que las celdas de grado del guardián - el medidor
  leía C 14 - 17, su parte estricta por píxel 0,83 (la regla falla en
  0,25). La barra de desplazamiento está ahora siempre; panel.wgsl promedia tantas
  muestras como téxeles cubre un píxel (hasta 16 en cada dirección): C 2 - 3, parte estricta
  0,05 - 0,09.
- **Una tasa de fotogramas muy por debajo de la del visor.** En el visor simulado de Monado
  la CI dibujaba a veces unos diez fotogramas por segundo (una compilación de depuración en lavapipe;
  la tasa del runtime es de veinte), y el guardián actuaba con el propio balanceo de la cabeza:
  a diez fotogramas por segundo los bordes iluminados de los edificios cercanos saltan varios
  píxeles por fotograma cuando la cabeza se mueve 5 cm - la imagen sin velar lee allí C 10
  (C 1 a veinte, nunca velado). Ese es el guardián velando lo que
  destella a esa tasa, como debe; compensa el giro de la cabeza, no
  su movimiento lateral. Las sesiones de la CI se compilan optimizadas y mantienen la
  tasa del runtime; un visor funciona a 72 - 120 Hz, donde el mismo balanceo en la
  ejecución del programa entero lee C 2, cortes incluidos, nunca velado.

- **Los glifos de la lluvia ceden a su luz promedio cuando son diminutos.** En el
  visor simulado de Monado en la CI (102 x 102 píxeles por ojo sobre 90
  grados: aproximadamente un píxel por grado) el guardián actuaba de 4 a 16 veces por
  ejecución, antes de este cambio, mientras el medidor leía C 1 - 2: la celda de un glifo de lluvia mide 1,4 grados, así que
  sus 5 x 7 puntos quedaban muy por debajo de un píxel, y cada píxel tomaba un punto
  de ellos - sobre un punto o no según la cabeza se balanceara una centésima de grado.
  Ahora una celda de menos de siete píxeles cede a su luz promedio (del todo por debajo de
  tres): la lluvia nunca velada, la parte estricta por píxel del medidor 0,11
  -> 0,02. En lo que el guardián sigue actuando allí es en los pilares de los resultados de la búsqueda,
  arriba.
  Desde una celda de siete píxeles en adelante - una vista de la ciudad de 327 píxeles de alto o más, cada
  tamaño de ventana en que se mide la ventana - la lluvia es exactamente como antes.

**El movimiento intenso no se ofrece en VR.** Medido como los diseños
(`vivid_motion_in_vr`, los tres diseños a 72, 90 y 120 Hz, sin proteger):
con la cabeza mirando alrededor o girando, la lectura del mundo - la que se
mantiene en VR - es **C 3 a 51** (el aspecto calmado: C 0); con la cabeza quieta y
en los vuelos lee C 0 - 4. VR dibuja el aspecto calmado diga lo que diga el
ajuste de la ventana; el guardián no cambia.

**No se afirma en VR.** VR aún no se ha ejecutado en un visor real. Estas son
las imágenes de los ojos tal como las dibuja el programa a tamaños de prueba, en un
renderizador por software, no un visor. La ciudad, los diseños y el programa entero se
miden a 72, 90 y 120 Hz; a los 80 Hz del Quest y los 144
Hz del Index solo se miden las propias imágenes de prueba del guardián (arriba), no la ciudad ni los
diseños. Y: lo que hacen las lentes,
el brillo de un panel (los nits de un visor) y su estroboscopio de baja
persistencia no se miden. Lo que hace el runtime después del programa - sus
propios menús y superposiciones, el límite o el passthrough mostrado cuando el jugador
sale del área de juego, su reproyección (ATW, ASW) - queda fuera del guardián.
La lectura de la pantalla de los giros rápidos propios de la cabeza sobre alto contraste
(la última fila de la tabla) no se mantiene. El detalle más fino que las celdas de grado del guardián
lo encuentra el medidor, no el guardián; y con la cabeza girando, un
patrón de casillas de uno o dos grados de ancho que se invierte puede parecerle movimiento
(la última imagen de cada celda se lee entre celdas, permitiendo lo que
eso pueda pasar por alto de un borde que se mueve). Con la cabeza sacudida deprisa (20 grados en cada dirección dos veces por segundo, hasta
250 grados por segundo) a 72 Hz sobre un destello, los velos de los dos ojos en el
mismo ángulo pueden diferir hasta 0,58 en un fotograma en el borde suave de un velo (el velo de
cada ojo se coloca desde la pose de la cabeza de su propio instante); la
comodidad binocular bajo el velo es una cuestión de un visor (confirmación de la review 12,
I-2; como antes de la review 12). La textura fina - franjas o casillas más finas que un
grado o dos - produce aliasing a los 2,7 píxeles por grado de las pruebas, así que un destello
sobre ella solo se mantiene aquí con la cabeza quieta (I-1). Si tú o alguien que mira tiene epilepsia o
se encuentra mal, quítate el visor.

## Lo que no se afirma

Las pruebas cubren las escenas de arriba, renderizadas por el renderizador por software de Mesa
(llvmpipe) y leídas por el medidor a partir de los fotogramas renderizados - no una GPU
real, no una pantalla real. El guardián ve la imagen en celdas de 16 píxeles
(mayores desde 2560 x 1600): un patrón más fino (casillas de pocos
píxeles) se iguala dentro de una celda y ella no lo ve - la ciudad no dibuja
ninguno que destelle (su detalle fino se calma según su velocidad); un patrón
así lo encuentra el medidor en una prueba. Mientras la vista se mueve, el
guardián alinea cada campo del último fotograma con este (un desplazamiento de
hasta tres celdas en cada dirección) y cuenta solo las celdas que el desplazamiento no
explica: un patrón de casillas más estrecho que unas ocho celdas que se invierte
tras una vista en movimiento puede parecerle movimiento - mientras la vista
está quieta se atrapa a cualquier tamaño desde una celda. El guardián trata el detalle
denso que pasa a toda velocidad como movimiento (por diseño: las cosas iluminadas que cruzan
no son un destello); que tal movimiento se mantenga dentro de la regla es obra del calmado
y es lo que miden las pruebas de arriba, a las tasas de fotogramas y tamaños de ventana
indicados - un giro más rápido, una pantalla mayor que 2560 x 1600 o una tasa de fotogramas
distinta de estas no se miden.

El brillo de un monitor, una pantalla muy grande a poca distancia o una GPU que
renderice de otro modo no se miden. Si tú o alguien que mira
tiene epilepsia o se encuentra mal, detente.
