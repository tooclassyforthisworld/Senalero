# Estado normativo

Fuentes: *Manual de Señalización y Dispositivos para el Control del Tránsito en Calles y Carreteras* (PDF de 2023 aportado al proyecto; las páginas citadas son las impresas) y [NOM-034-SCT2/SEDATU-2022](https://micrs.sct.gob.mx/images/DireccionesGrales/DGST/Normas_Oficiales_Mexicanas/NOM-034-SCT2_SEDATU-2022.pdf). El cotejo se hizo sobre texto extraído y una muestra de figuras, no sobre el documento completo.

## Cotejado con el Manual

| Elemento | Valor aplicado | Fuente |
|---|---|---|
| Destino bajo | alturas 30/40/56; letra 16/20/25; radio 2/3/4; filete 1/1.5/2; margen al escudo o flecha 2/3/4; escudo y flecha 24/30/37.5 | Tablas III.4-10 |
| Destino elevado (letra ≥ 26) | 244×122, 366×152, 488×244; letra 26/30/35; radio 8; filete 4; escudo 52/60/70; flecha 39/45/52.5 | Tabla III.4-11 |
| Señales en puente (SID-15 previo y decisivo) | un tablero por carril y un destino por tablero; altura, letra y serie comunes; 122 cm solo un renglón; previa: escudo y leyenda centrados arriba, flecha hacia abajo centrada; decisiva: flechas de frente o a los lados, escudo en la orilla | págs. 272–273, 282, 288, 307 y 321; figuras III.4-31, 44 y 55 |
| Longitudes de tablero en puente | 244, 305, 366 y 488 | Tabla III.4-11.1 y figura III.4-31 |
| Flechas informativas | 1.5 veces la letra (2 veces con dos renglones); hacia abajo, 1.5 veces; trazo de rombo y flecha hacia abajo | Figura III.4-35, pág. 291 |
| Posición del filete | a la orilla de la lámina, sin margen, en todos los tableros | Figuras III.2-1, III.4-1, III.4-31 y III.5-1 |
| Nomenclatura | 90×40 y 40×40; 80×35 y 35×35; 70×30 y 35×30; elevada 300 a 360×45 | Tabla III.4-2 |
| Filete de nomenclatura | 1 cm; radio 2 (elevada: filete 4, radio 8) | pág. 229 y tabla III.4-2 |
| Letras de nomenclatura | tipo, localidad y C.P. 3 cm; nombre 10/8/7 cm; serie 4 | Tabla III.4-8, pág. 256 |
| Series de letra | se prefiere la serie 1; la 2 o 3 solo si el texto no cabe (Señalero prueba también las intermedias 1.5 y 2.5); número de los escudos federal, estatal y rural en serie 3 | págs. 259 y 292; figuras III.4-23 a 27 |
| Justificación de nomenclatura | hacia el poste o la unión de los tableros; elevada centrada y en un renglón | págs. 256 y 258 |
| Preventivas, turísticas y de servicios | lados 30 a 117; radio y filete | Tablas III.2-1 y III.5-1 |
| Tableros adicionales de un renglón | 42×10 a 152×40 (preventivas); 30×10 a 117×40 | Tablas III.2-2 y III.5-2 |
| Escudos | federal, estatal y ciclista (SII-16) 45×60; rural 60×62.2; negro sobre blanco; abreviaturas de entidad | Figuras III.4-23 a 26, tabla III.4-9 |
| Colores | áreas CIE | tabla III.2-4 (coincide con la tabla 16 de la NOM-034) |

## Contradicciones encontradas en el Manual

- **Filete de destino:** el apéndice A5 indica 2 cm para tableros de 40 cm y 3 cm para elevados; las tablas III.4-10 y III.4-11 indican 1.5 y 4 cm. Se siguieron las tablas.
- **Margen del filete:** el apéndice A5.3.2 pide una separación a la orilla igual al filete, y la pág. 229 habla de un «marco» de 1 cm, como en el manual de 1986. Las figuras muestran el filete a la orilla; se siguen las figuras.
- **Letra de la nomenclatura elevada:** las figuras III.4-21 y 22 dicen serie 4; el texto de la pág. 258 dice «preferentemente Serie 1». Se usa el peso regular; el botón «Negrita» permite cambiarlo.

## Elegido por la aplicación (no viene del Manual consultado)

- Peso regular en rutas ciclistas (requisito del proyecto).
- Trazo de los escudos y la bicicleta: calcado automáticamente de la lámina SII-7 a SII-16 (`tools/shields-reference.png`, con `tools/trace_shields.py`); no es el archivo CAD oficial. Los textos usan Tipografía México. Las flechas de señales informativas (destino y puente) siguen la figura III.4-35; las de vuelta en U y doble sentido, y las de preventivas, servicios, turísticas y nomenclatura, son trazos propios.
- Anchura del panel de flecha en nomenclatura elevada (el doble de la altura).
- Posición del campo de delegación (requisito local).
- Nombre de vía en dos renglones en señales bajas (no se encontró una regla en las partes consultadas; el Manual sí pide un solo renglón en las elevadas). La letra se mantiene en 7 cm o más (6 cm en 80×35) o se muestra un aviso; en la placa adosada de 70×30, dos renglones no alcanzan ese mínimo.
- Altura de letra de los tableros adicionales y tamaño del símbolo.
- En puente: 15 cm entre tableros; posiciones verticales; en la previa de dos renglones el interlineado se aprieta (unas 1.6 veces la letra) para caber en 152 cm con la flecha completa; se admiten tres renglones marcados con |.

## Pendiente

- NOM-086-SCT2-2023 (zonas de obra), NOM-036-SCT2-2023 (rampas de emergencia), NOM-033-SCT2-2024 y NOM-037-SICT2-2026 (barreras de protección) no se revisaron ni se aplican.
- No incluye el catálogo de claves SP/SII/SIS/SIT ni sus pictogramas: se importan como SVG (solo rellenos, en un color).
- En puente: tableros azules de destinos turísticos o de servicios con su pictograma; salida SII-19b bajo el tablero; estructura del puente; no se limita a cuatro destinos cuando hay más de cuatro carriles.
- Escudos de vías urbanas (SII-17 y SII-18); tableros diagramáticos; tableros adicionales de dos o tres renglones; cruz roja de SIS-4/17.
