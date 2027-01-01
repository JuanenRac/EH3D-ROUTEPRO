# EH3D-ROUTEPRO: not yet

Good ideas that are not in the current version. Writing them here keeps anybody from implementing them early or twice.

| Idea | Why not yet | Revisit when |
|---|---|---|
| Measuring a part cut with the offset of the cutter | Closed paths can be offset by the radius (`cutter_mm`), checked by tests only; open paths stay as drawn | a person cuts a part on a real machine and measures it |
| The spindle, the vacuum, the tool change and the steps per millimetre on a real machine | A whole routing job has been run on a Bungard CCD machine, but none of these, nor anything else beyond it, is declared as tested | a person checks each of them on the machine |
| Height map of the table read from the server | The levelled plan takes a map that the caller gives; the server keeps maps, but no probe has measured a real table | a probe measures a real table and the server stores the map |
| Arcs and curves of the plot | Only the straight moves of HP-GL are understood and the other commands are ignored | a real plot with arcs is given and a test compares the result |
| Cutting several boards in one job without a panel | A panel repeats one board; separate boards are separate jobs | a person asks for it with a real example |
| Packages with the classic programs inside | The release carries this program alone, and the drilling program is another repository | the suite has a single package for the Bungard workflow |
