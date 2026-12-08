#import "../lib.typ": diagram, block, row, column, frame, link
#set page(width: auto, height: auto, margin: 5mm)
#set text(font: ("Inter", "Libertinus Sans"))

// The encoder is a column of two blocks; the row moves it as one unit.
#let encoder = column((
  block("conv", [$W_1 x + b_1$], width: 3.2),
  block("act", [$phi(W_2 h_1 + b_2)$], width: 3.2),
), gap: 0.45)
#let readout = block("readout", [$W_3 h_2$], width: 2.2, height: 0.55)
#let nodes = row((encoder, readout), gap: 1.5)
#let (conv, act, readout-node) = nodes

// Read the placed positions when a route needs explicit waypoints.
#let skip-y = -1.7
#let skip = link("act.south", "readout.south",
  via: ((act.at.at(0), skip-y), (readout-node.at.at(0), skip-y)),
  dashed: true, label: [$"skip"$])

#diagram(
  nodes: nodes,
  groups: (frame((conv, act), label: [Encoder]),),
  connections: (
    link("conv.south", "act.north"),
    link("act.east", "readout.west"),
    skip,
  ),
  width: 130mm,
)
