# Cómo construir señales compuestas

Una señal compuesta es una pila de tableros. Cada tablero es una capa del panel lateral: se dibuja de arriba hacia abajo, centrado respecto del más ancho.

## Ejemplo 1: destino con placa de calle (SID-13 + SII)

1. Pulse «Nuevo». Aparece un tablero de destino.
2. En «Texto» escriba Champotón. Elija la flecha ↑ y póngala a la izquierda.
3. Active «Escudo de ruta», escriba 180 y déjelo a la izquierda.
4. Pulse «Añadir renglón». Escriba Escárcega, flecha →, a la derecha.
5. Ajuste el tablero a 244 × 72 cm con letra de 20 cm.
6. Pulse «+ Calle». En «Nombre de vía» escriba Av. Solidaridad y borre los demás textos.
7. Elija «Adosada» y luego fije 200 × 30 cm con letra de 16 cm.
8. Active «Panel independiente», elija ↔, póngalo a la derecha y borre la demarcación.
9. Exporte: Archivo ▸ Exportar como SVG… o Exportar como DWG….

Archivo de ejemplo: examples/sid-street.rotulo

## Ejemplo 2: destinos con vuelta en U

1. Primer tablero: Aguascalientes, flecha ↑ a la derecha, escudo 70 a la derecha.
2. Mida 244 × 40 cm con letra de 20 cm.
3. Duplique el tablero (Ctrl+D; en macOS, ⌘D).
4. En la copia escriba Durango, flecha ↶ a la izquierda, escudo 45 con sufijo D a la izquierda.
5. Duplique la copia y cambie el texto a Zacatecas.
6. Use «Subir» y «Bajar» para ordenar los tableros. El círculo oculta o muestra cada capa.

Archivo de ejemplo: examples/u-turn.rotulo

## Nomenclatura en Aguascalientes

Sin panel independiente, el campo «Delegación» se alinea a la esquina que elija. Con panel independiente, el panel muestra la demarcación y el sentido, y la delegación no se dibuja.

## Antes de fabricar

La barra de estado avisa si un texto no cupo y la letra quedó más chica que la altura fijada. En ese caso, ensanche el tablero. Revise las medidas contra el Manual y las normas vigentes: la aplicación no sustituye el proyecto de señalamiento.
