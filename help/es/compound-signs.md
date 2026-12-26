# Cómo construir señales compuestas

Una señal compuesta es una pila de tableros. Cada tablero es una capa del panel lateral: se dibuja de arriba hacia abajo, centrado respecto del más ancho.

## Ejemplo 1: destino con placa de calle (SID-13 + SII)

1. Pulse «Nuevo». Aparece un tablero de destino.
2. En «Texto» escriba Champotón. Elija la flecha ↑ y póngala a la izquierda.
3. Active «Escudo de ruta», escriba 180 y déjelo a la izquierda.
4. Pulse «Añadir renglón». Escriba Escárcega, flecha →, a la derecha.
5. Ajuste el tablero a una anchura de 305 cm, una altura de 122 cm y letra de 26 cm (medidas de tablero elevado).
6. Pulse «+ Calle» y elija «Elevada». En «Nombre de vía» escriba Av. Solidaridad: la señal elevada lleva un solo renglón.
7. Fije 215 cm de anchura y 45 cm de altura, con letra de 20 cm.
8. Active «Panel independiente», elija ↔ y póngalo a la derecha. Junto con el panel (90 cm), la placa mide lo mismo que el tablero de destino.
9. Exporte: Archivo ▸ Exportar como SVG… o Exportar como DWG….

Archivo de ejemplo: examples/sid-street.senalero

## Ejemplo 2: destinos con vuelta en U

1. Primer tablero: Aguascalientes, flecha ↑ a la derecha, escudo 70 a la derecha.
2. Mida 300 cm de anchura por 40 cm de altura, con letra de 20 cm.
3. Duplique el tablero (Ctrl+D; en macOS, ⌘D).
4. En la copia escriba Durango, flecha ↶ a la izquierda, escudo 45 con sufijo D a la izquierda.
5. Duplique la copia y cambie el texto a Zacatecas.
6. Use «Subir» y «Bajar» para ordenar los tableros. El círculo oculta o muestra cada capa.

Archivo de ejemplo: examples/u-turn.senalero

## Nomenclatura en Aguascalientes

Sin panel independiente, el campo «Delegación» se alinea a la esquina que elija. Con panel independiente, el panel muestra la demarcación y el sentido, y la delegación no se dibuja.

## Peso de la letra

Las señales usan de manera predeterminada los pesos en negrita (series 1 a 3). La nomenclatura y las señales con «Ruta ciclista» activado usan el peso regular (serie 4). El botón «Negrita» cambia el peso del tablero seleccionado.

## Escudos de ruta

Con «Escudo de ruta» activado, elija «Federal», «Estatal» (con la abreviatura de la entidad), «Rural» o «Ciclista» (vía ciclista de trazo independiente, SII-16). El escudo ciclista activa «Ruta ciclista». Para el escudo federal de cuota (SII-8), elija «Federal» y escriba D en «Sufijo».

## Nombres de vía en uno y dos renglones

En las señales bajas, «Renglones del nombre» ofrece tres opciones. «Automático» usa dos renglones solo si así la letra queda más grande. «Un renglón» y «Dos renglones» fijan la disposición. El corte se hace en el espacio que deja los renglones más parejos; para elegirlo, escriba | en el nombre, como en Elvia|Carrillo Puerto. La señal elevada lleva siempre un renglón.

En las imágenes, a la izquierda va un renglón y a la derecha dos. Son placas en poste de 90 × 40 cm con letra de hasta 10 cm. El tipo de vía, el fraccionamiento, el código postal y la delegación son datos de muestra.

En «Automático», Gertrudis Bocanegra, Ana María Rico Galán, Valentina Ramírez Avitia y Dolores Ibárruri La Pasionaria pasan a dos renglones. En un renglón, los dos últimos quedan por debajo de la letra mínima de 7 cm.

![Rita Guerrero a Elena Garro](../img/names-1.svg)

![Margarita Magón a Josefa Ortiz](../img/names-2.svg)

![Emma Goldman a Federica Montseny](../img/names-3.svg)

Archivo de ejemplo: examples/women.senalero

## Antes de fabricar

La barra de estado avisa si un texto no cupo y la letra quedó más chica que la altura fijada. En los nombres de vía de señales bajas, el aviso sale cuando la letra baja del mínimo del Manual. En esos casos, ensanche el tablero. Revise las medidas contra el Manual y las normas vigentes: la aplicación no sustituye el proyecto de señalamiento.
