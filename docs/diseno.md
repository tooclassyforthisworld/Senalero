# Diseño de Señalero

## Nombre

**Señalero**: nombre corto, de una palabra, que alude a lo que se produce: señales (GNOME HIG, «App Naming»). ID: `io.github.tooclassyforthisworld.Senalero`. No se ha hecho búsqueda de marcas ni de otras aplicaciones con el mismo nombre.

## Paleta de la interfaz (libadwaita)

| Uso | Claro | Oscuro |
|---|---|---|
| Ventana | #FAFAFB | #222226 |
| Barras | #FFFFFF | #2E2E32 |
| Panel lateral | #EBEBED | #2E2E32 |
| Campos | #FFFFFF | #1D1D20 |
| Acento | #3584E4 | #3584E4 |

Sigue la apariencia del sistema.

## Paleta de las señales

Aproximaciones sRGB. La norma define áreas CIE x,y (tabla 16) y las pruebas comprueban que blanco, amarillo, rojo, verde y azul caen dentro de las áreas diurnas.

| Color | sRGB | Uso |
|---|---|---|
| Blanco | #FFFFFF | Leyendas, nomenclatura, fondo de escudos |
| Negro | #000000 | Nomenclatura, preventivas |
| Verde | #006B47 | SID |
| Azul | #0050A4 | SIS, SII de servicios, SIT |
| Amarillo | #FFCD00 | SP |
| Rojo | #AF1218 | Reservado (cruz de auxilio; aún sin uso) |

## Ventana

```
[Archivo][Editar][Insertar][Ver][Ayuda]                         (en macOS: barra global)
[Nuevo Abrir Guardar] [+SID +Calle +SP +SIS +SIT] [Deshacer Rehacer] [− Ajustar + Retícula]   [SVG DWG]
+--------------------------------------------------+---------------------------+
| Lienzo (vista = exportación; retícula de 10 cm)  | Panel lateral (360 px)    |
+--------------------------------------------------+---------------------------+
| Avisos / estado                                                        Zum % |
```

Barra de herramientas: cinco grupos (documento, insertar, historial, vista, exportar).

## Panel lateral

1. **Capas**: un renglón por tablero, visibilidad, subir, bajar, duplicar, eliminar.
2. **Dimensiones**: medidas normativas de un clic; anchura, altura y altura de letra; botones «Negrita» y «Ruta ciclista».
3. **Contenido**, según el tipo: textos, flechas, escudos (federal, estatal o rural), modelo de nomenclatura, pictograma SVG, tablero adicional.

### Ejemplo: nomenclatura de Aguascalientes (`examples/nomenclature-ags.senalero`)

```
Capas
  ● [SII · Madero]
    Subir  Bajar  Duplicar  Eliminar
Dimensiones (cm)
  [90 × 40]  80 × 35
  Anchura          90
  Altura           40
  Altura de letra  10
  Negrita (apagado)
Señal de nomenclatura
  [En poste]  Adosada  Elevada
  Tipo de vía      Avenida
  Nombre de vía    Madero
  Fraccionamiento  Zona Centro
  Código postal    20000
Panel de sentido
  Panel independiente (apagado)
Aguascalientes
  Delegación       Delegación Morelos
  ↖  [↗]  ↙  ↘
```

## Menú principal y atajos

En macOS se usa la barra global; en Linux y Windows, una barra dentro de la ventana. **GPUI 0.3 no publica el menú en la barra global de Unity** (haría falta DBusMenu).

| Menú (EN / ES) | Acción (EN) | Acción (ES) | Atajo |
|---|---|---|---|
| File / Archivo | New Document | Documento nuevo | `Ctrl/⌘+N` |
| File / Archivo | Open… | Abrir… | `Ctrl/⌘+O` |
| File / Archivo | Save | Guardar | `Ctrl/⌘+S` |
| File / Archivo | Save As… | Guardar como… | `Ctrl/⌘+Shift+S` |
| File / Archivo | Export as SVG… | Exportar como SVG… | `Ctrl/⌘+E` |
| File / Archivo | Export as DWG… | Exportar como DWG… | `Ctrl/⌘+Shift+E` |
| File / Archivo | Quit Señalero | Salir de Señalero | `Ctrl/⌘+Q` |
| Edit / Editar | Undo | Deshacer | `Ctrl/⌘+Z` |
| Edit / Editar | Redo | Rehacer | `Ctrl/⌘+Shift+Z` |
| Edit / Editar | Duplicate Board | Duplicar tablero | `Ctrl/⌘+D` |
| Edit / Editar | Delete Board | Eliminar tablero | `Ctrl/⌘+BACKSPACE` |
| Edit / Editar | Move Board Up | Subir tablero | `Alt/⌥+UP` |
| Edit / Editar | Move Board Down | Bajar tablero | `Alt/⌥+DOWN` |
| Insert / Insertar | Destination Board | Tablero de destino | `Alt/⌥+1` |
| Insert / Insertar | Street Name Sign | Señal de nomenclatura | `Alt/⌥+2` |
| Insert / Insertar | Warning Sign | Señal preventiva | `Alt/⌥+3` |
| Insert / Insertar | Service Sign | Señal de servicios | `Alt/⌥+4` |
| Insert / Insertar | Tourist Sign | Señal turística | `Alt/⌥+5` |
| View / Ver | Zoom In | Acercar | `Ctrl/⌘+=` |
| View / Ver | Zoom Out | Alejar | `Ctrl/⌘+-` |
| View / Ver | Zoom to 100% | Zum al 100 % | `Ctrl/⌘+0` |
| View / Ver | Zoom to Fit | Ajustar el zum | `Ctrl/⌘+9` |
| View / Ver | Show Grid | Mostrar la retícula | `Ctrl/⌘+'` |
| View / Ver | Show Sidebar | Mostrar el panel lateral | `F9` |
| View / Ver | Switch Language | Cambiar de idioma | `Ctrl/⌘+Shift+L` |
| Help / Ayuda | Señalero Help | Ayuda de Señalero | `F1` |

Además: `Esc` cierra menús y ayuda. En los campos de texto: copiar, cortar, pegar, seleccionar todo, Inicio y Fin.
