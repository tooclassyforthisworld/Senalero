# Building compound signs

A compound sign is a stack of boards. Each board is a layer in the sidebar, drawn top to bottom and centered on the widest one.

## Example 1: destination with street plate (SID-13 + SII)

1. Press "New". A destination board appears.
2. Type Champotón in "Text". Choose the ↑ arrow and put it on the left.
3. Turn on "Route Shield", type 180 and keep it on the left.
4. Press "Add Line". Type Escárcega, arrow →, on the right.
5. Set the board to a width of 305 cm, a height of 122 cm and 26 cm letters (elevated board sizes).
6. Press "+ Street" and choose "Elevated". Type Av. Solidaridad in "Street name": elevated signs hold a single line.
7. Set a width of 215 cm and a height of 45 cm, with 20 cm letters.
8. Turn on "Separate panel", choose ↔ and put it on the right. With the panel (90 cm), the plate is as long as the destination board.
9. Export: File ▸ Export as SVG… or Export as DWG….

Example file: examples/sid-street.senalero

## Example 2: destinations with U-turns

1. First board: Aguascalientes, ↑ arrow on the right, shield 70 on the right.
2. Set a width of 300 cm and a height of 40 cm, with 20 cm letters.
3. Duplicate the board (Ctrl+D; ⌘D on macOS).
4. In the copy type Durango, ↶ arrow on the left, shield 45 with suffix D on the left.
5. Duplicate the copy and change the text to Zacatecas.
6. Use "Up" and "Down" to reorder boards. The circle hides or shows each layer.

Example file: examples/u-turn.senalero

## Gantry signs: advance and decision boards

They tell drivers which lane or exit to take (SID-15, "previa elevada" and "decisiva elevada"). The advance sign hangs at least 200 m before the fork, with a down arrow over each lane. The decision sign hangs at the fork, with arrows pointing ahead, sideways or diagonally. Each board is one lane.

1. Press “+ Gantry”, or use Insert ▸ Advance Gantry Sign or Decision Gantry Sign.
2. Type the destination in “Text”. To split it into two lines type |, as in San Francisco|de los Romo, or choose “Two Lines”. “Automatic” uses two only when the name does not fit in one.
3. On a decision board, choose the arrow. It goes on the side it points to; you can change that.
4. Add the other lanes. Layers are listed from left to right: “Up” moves a board left and “Down” moves it right.

Consecutive boards of the same kind hang from one gantry and share height, letter height and series: the longest legend sets them. Two lines need a board at least 152 cm tall; the status bar warns when they do not fit.

![Figure III.4-31: decision sign above, advance sign below](../img/gantry-1.svg)

![Two-line destinations](../img/gantry-2.svg)

Example files: examples/gantry.senalero and examples/gantry-two-lines.senalero

## Street names in Aguascalientes

Without a separate panel, the "Borough" field is aligned to the corner you choose. With a separate panel, the panel shows municipality and direction, and the borough is not drawn.

## Letter weight

Signs use the bold weights (Series 1 to 3) by default. Street names and boards with "Cycle Route" turned on use the regular weight (Series 4). The "Bold" button changes the weight of the selected board.

## Route shields

With "Route Shield" on, choose "Federal", "State" (with the state abbreviation), "Rural" or "Cycle" (independent cycle route, SII-16). The cycle shield turns on "Cycle Route". For the federal toll shield (SII-8), choose "Federal" and type D in "Suffix".

## Street names in one and two lines

On low signs, "Name lines" offers three choices. "Automatic" uses two lines only when that gives a larger letter. "One Line" and "Two Lines" fix the arrangement. The name breaks at the space that makes the lines most even; to choose the break, type | in the name, as in Elvia|Carrillo Puerto. Elevated signs always hold one line.

In the pictures, one line is on the left and two lines on the right. They are 90 × 40 cm post plates with letters up to 10 cm. Street type, neighborhood, postal code and borough are sample data.

With "Automatic", Rosario Castellanos, Leonora Carrington, Gertrudis Bocanegra, Ana María Rico Galán, Valentina Ramírez Avitia and Dolores Ibárruri La Pasionaria wrap to two lines. In one line, the last two fall below the 7 cm minimum letter.

![Rita Guerrero to Elena Garro](../img/names-1.svg)

![Margarita Magón to Josefa Ortiz](../img/names-2.svg)

![Emma Goldman to Federica Montseny](../img/names-3.svg)

Example file: examples/women.senalero

## Before manufacturing

The status bar warns when a text did not fit and the letter ended up smaller than the set height. For street names on low signs, the warning appears when the letter falls below the Manual minimum. Widen the board in those cases. Check sizes against the current Manual and standards: the app does not replace a signing project.
