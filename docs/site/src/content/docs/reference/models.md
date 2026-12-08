---
title: Models API
description: Abstract blocks, circular states, groups, and directed signal-flow links.
---

Import `diagram`, `model-layer`, `block`, `node`, `group`, and `link` from `lib.typ`.
They are also available through the `models` module.

## diagram

`diagram(..args)` accepts the same named arguments as
[`circuit`](/neurona/reference/circuits/), including two additional collections:
`nodes: ()` for blocks/states and `groups: ()` for background frames. Both
collections also work directly in `circuit`. Every collection is optional.

This is the shared circuit renderer, with no required biological elements.
`width`, `unit`, `font-size`, and `line-width` behave identically. Block and
node bodies use native Typst text/math; dimensions are explicit and do not
automatically grow to fit the content.

## model-layer

```typst
model-layer(id, body: none, at: (0, 0), width: 0.9, height: 1.8,
  planes: 3, offset: (0.14, 0.1), slant: 0.25, grid: (4, 6),
  fill: rgb("e6f0f2"), color: rgb("397986"), ports: (:))
```

A perspective array of activity planes for architectural figures. Rear planes
are drawn first; the front face contains the optional dot grid. `planes` is
a positive integer. `offset` gives nonnegative horizontal/vertical separation
between planes. `slant` tilts the horizontal edges upward to the right.
`grid` gives positive column/row counts; use `grid: none` for plain planes.
`fill` and `color` supply the face and outline/activity colors.

`at` is the front face's center. Width and height describe that face; the
complete stack also includes its slant and rear-plane offsets. An optional
`body` label sits beneath the front face. Dot density and plane count are
editable schematic choices; annotate actual model dimensions separately.

Directional ports land on the visible stack boundary: `east` on the front
right edge, `west` on the rear left edge, `north` at the rear top, and `south`
at the front bottom. Corner ports also follow the projected plane geometry.
Custom ports remain offsets from the front face's center.

## block

```typst
block(id, body, at: (0, 0), width: 2, height: 0.8, radius: 0.12,
  fill: rgb("edf2f6"), color: rgb("344c66"), ports: (:), border: true)
```

A rounded rectangle centered at `at`. `body` accepts Typst content. `color`
sets its outline and text; `radius` sets the corner rounding in canvas units.
Use `radius: 0` for square corners. Width/height must be positive and the
corner radius nonnegative. `border: false` removes the outline and keeps the
fill; with `fill: none` it draws bare text.

## node

```typst
node(id, body, at: (0, 0), radius: 0.3,
  fill: white, color: rgb("344c66"), ports: (:), border: true)
```

A circular state or computational unit. `radius` must be positive.
`border: false` removes the outline, which suits an operator such as `$+$`.

## Ports and IDs

All three node constructors expose `north`, `south`, `east`, `west`, `center`,
`north-east`, `north-west`, `south-east`, and `south-west`.

Circle diagonal ports sit on the circumference at 45 degrees. Block corner
ports use the rectangle's bounding corners; for rounded blocks, use cardinal
or custom boundary ports when precise attachment matters.

Custom `ports` map names to offsets from the component center. They must
have nonempty names, contain no dots, and not replace the standard ports.
For a width-2 block, `ports: (input: (-1, 0.2))` places an input on its left
edge. Address it as `"id.input"`.

IDs must be nonempty, contain no dots, and be unique across nodes, cells,
populations, and junctions. The `__paradigm-` prefix is reserved.

## group

```typst
group(label: none, at: (0, 0), width: 3, height: 3,
  fill: rgb("f5f7fa"), color: rgb("b0bdca"),
  label-color: rgb("536371"), dashed: false)
```

A background frame with an optional label above its top edge.
Dimensions must be positive. `color` sets the border; `label-color` sets
text color. The label is not measured, so leave room for it in the
surrounding layout. `fill: none` makes the interior transparent.

Groups are drawn in tuple order before other elements. List outer groups
before inner groups to nest frames visually. Groups have no IDs, ports,
membership, or coordinate transformations. Moving a group does not move its
contents; edit their positions together when needed.

## row and column

```typst
row(items, at: (0, 0), gap: 0.7, align: "center")
column(items, at: (0, 0), gap: 0.7, align: "center")
```

Place nodes without manual coordinates. Both return the flattened nodes with
new `at` positions, ready for `nodes: ...` in `diagram` or `circuit`.

`items` accepts single nodes and arrays returned by an earlier `row` or
`column` call. A nested layout moves as one unit, so a stacked module keeps its
internal arrangement inside a row. `gap` is measured between drawing bounds,
not centers, and must be nonnegative. `at` is the center of the complete layout
after insertion.

`row.align` accepts `"center"`, `"top"`, or `"bottom"`. `column.align` accepts
`"center"`, `"left"`, or `"right"`. Nodes and nested layouts keep their IDs and
ports, so `link` works unchanged. Layouts require explicit coordinates; layer
sites and other semantic positions are rejected.

Read placed positions from the returned nodes when a route needs explicit
waypoints:

```typst
#let nodes = row((a, b), gap: 1)
#let (left, right) = (nodes.at(0).at, nodes.at(1).at)
#diagram(
  nodes: nodes,
  connections: (link("a.south", "b.south",
    via: ((left.at(0), -1.5), (right.at(0), -1.5))),),
)
```

## frame

```typst
frame(nodes, label: none, padding: 0.45,
  fill: rgb("f5f7fa"), color: rgb("b0bdca"),
  label-color: rgb("536371"), dashed: false)
```

Return a `group` sized to enclose the given placed nodes. Pass the result in
`groups: (...)`. Only node drawing bounds count: labels, annotations, and
connections are excluded, so increase `padding` when they extend past the
frame. Perspective layers include their rear planes and slant.

Call `frame` after placement. A node array from `row` or `column` carries its
final positions; the same array before placement still holds the old ones.
`padding` must be nonnegative. All other arguments match `group`.

## link

```typst
link(source, target, directed: true, color: rgb("426f91"),
  via: (), controls: (), dashed: false, label: none,
  label-at: 0.5, label-offset: (0, 0.15), weight: 1, target-gap: 0.04,
  arrow: ">")
```

A directed signal-flow arrow, or an unmarked line with `directed: false`.
No biological sign is implied. The returned record uses `effect: "directed"`
or `"unspecified"` and works in either `diagram` or `circuit`.

Endpoints accept coordinates, layer sites, or `"id.port"`. Use either `via`
waypoints or one/two Bezier `controls`. For a recurrent connection, select
distinct ports and supply controls outside the component.

`arrow` selects the end mark: `">"` (default triangle), `"|"` (bar), `"o"`
(circle), `"x"` (cross), or `none`. `directed: false` removes the mark.

Marks that share the line's axis, such as `+` and `*`, merge with the stroke
and do not read as symbols. Draw an operator as a borderless `node` instead;
the line then stops at the operator on both sides:

```typst
#diagram(
  nodes: (block("a", [$W x$]), node("add", $+$, at: (3, 0), radius: 0.18,
    fill: none, border: false), block("b", [$+ b$], at: (5, 0))),
  connections: (link("a.east", "add.west"), link("add.east", "b.west")),
)
```

`weight` scales stroke thickness and must be positive. It does not encode
or compute a numerical model weight. `target-gap` is a nonnegative terminal
clearance in canvas units; it only applies to marked paths. Mathematical
weights can be shown with `label: [$W$]`.

See [Models and architectures](/neurona/guides/models/) for complete examples.
