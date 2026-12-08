/// Abstract model diagrams use the circuit renderer and need no biological cells.
#import "circuits.typ": circuit, projection

/// A functional component. Custom ports are offsets from its center in canvas units.
/// `border: false` removes the outline, which suits operators and plain labels.
#let block(id, body, at: (0, 0), width: 2, height: 0.8, radius: 0.12,
  fill: rgb("edf2f6"), color: rgb("344c66"), ports: (:), border: true) = (
  id: id, label: body, at: at, width: width, height: height, radius: radius,
  shape: "block", fill: fill, color: color, ports: ports, border: border,
)

/// A circular state or abstract computational unit; body may contain Typst math.
/// `border: false` removes the outline; with `fill: none` it draws a bare
/// operator such as `$+$` or `$times$` at a junction.
#let node(id, body, at: (0, 0), radius: 0.3,
  fill: white, color: rgb("344c66"), ports: (:), border: true) = (
  id: id, label: body, at: at, width: radius * 2, height: radius * 2,
  radius: 0, shape: "circle", fill: fill, color: color, ports: ports,
  border: border,
)

/// A schematic array of activity, drawn as perspective planes.
/// Grid density and plane count describe the glyph, not inferred model dimensions.
#let model-layer(id, body: none, at: (0, 0), width: 0.9, height: 1.8,
  planes: 3, offset: (0.14, 0.1), slant: 0.25, grid: (4, 6),
  fill: rgb("e6f0f2"), color: rgb("397986"), ports: (:)) = (
  id: id, label: body, at: at, width: width, height: height, radius: 0,
  shape: "layer", planes: planes, offset: offset, slant: slant, grid: grid,
  fill: fill, color: color, ports: ports,
)

/// A background frame. Position/extent are explicit; labels sit above its top edge.
/// Groups do not transform their contents. Draw outer frames before inner frames.
#let group(label: none, at: (0, 0), width: 3, height: 3,
  fill: rgb("f5f7fa"), color: rgb("b0bdca"), label-color: rgb("536371"), dashed: false) = (
  label: label, at: at, width: width, height: height,
  fill: fill, color: color, label-color: label-color, dashed: dashed,
)

/// Signal flow has no implied excitatory/inhibitory biological meaning.
/// Use controls for curved/recurrent paths, via for explicit polygonal routes.
/// `arrow` sets the end mark: `">"` (default triangle), `"|"` (bar), `"o"`
/// (circle), `"x"` (cross), or `none`. Draw operators such as `+` or `*` as a
/// borderless `node`, where they sit between segments instead of merging with
/// the line.
#let link(source, target, directed: true, color: rgb("426f91"),
  via: (), controls: (), dashed: false, label: none,
  label-at: 0.5, label-offset: (0, 0.15), weight: 1, target-gap: 0.04,
  arrow: ">") = {
  assert(arrow in (">", "|", "o", "x", none),
    message: "Unsupported arrow mark. Use \">\", \"|\", \"o\", \"x\", or none; draw operators such as + or * as a node.")
  projection(
    source, target, effect: if directed { "directed" } else { "unspecified" },
    color: color, via: via, controls: controls, dashed: dashed, label: label,
    label-at: label-at, label-offset: label-offset, weight: weight,
    target-gap: target-gap, mark: if directed { arrow } else { none },
  )
}

/// The inclusive drawing bounds of one node, relative to its center.
/// Perspective layers include their rear planes and slant. Labels are excluded.
#let node-bounds(n) = {
  let (w, h) = (n.width / 2, n.height / 2)
  if n.shape == "layer" {
    let (dx, dy) = (n.offset.at(0) * (n.planes - 1), n.offset.at(1) * (n.planes - 1))
    let t = n.slant / 2
    (left: -w - dx, right: w, bottom: -h - t, top: h + t + dy)
  } else {
    (left: -w, right: w, bottom: -h, top: h)
  }
}

#let check-layout(nodes, caller) = {
  assert(nodes.len() > 0, message: caller + " needs at least one node")
  for n in nodes {
    assert(type(n.at) == array and n.at.len() == 2,
      message: caller + " needs explicit coordinates, not layer sites")
  }
}

#let flatten-items(items) = {
  let out = ()
  for item in items {
    if type(item) == array { out += flatten-items(item) } else { out.push(item) }
  }
  out
}

#let cluster-bounds(cluster) = {
  let boxes = cluster.map(n => {
    let b = node-bounds(n)
    (left: n.at.at(0) + b.left, right: n.at.at(0) + b.right,
      bottom: n.at.at(1) + b.bottom, top: n.at.at(1) + b.top)
  })
  (left: calc.min(..boxes.map(b => b.left)), right: calc.max(..boxes.map(b => b.right)),
    bottom: calc.min(..boxes.map(b => b.bottom)), top: calc.max(..boxes.map(b => b.top)))
}

#let shift(cluster, dx, dy) = cluster.map(n => n + (at: (n.at.at(0) + dx, n.at.at(1) + dy)))

#let clusters(items, caller) = {
  assert(items.len() > 0, message: caller + " needs at least one node")
  let out = items.map(it => if type(it) == array { it } else { (it,) })
  for cluster in out {
    assert(cluster.len() > 0, message: caller + " needs a nonempty group")
    for n in cluster {
      assert(type(n.at) == array and n.at.len() == 2,
        message: caller + " needs explicit coordinates, not layer sites")
    }
  }
  out
}

/// Place nodes left to right and return the flattened, repositioned nodes.
/// Items may be single nodes or arrays produced by `row` or `column`, so a
/// stacked module moves as one unit. Spacing is measured between drawing
/// bounds, not between centers. `at` is the center of the complete row.
/// `align` is `"center"` (default), `"top"`, or `"bottom"`.
///
/// ```typst
/// #let layer = model-layer("input", planes: 1, body: [$x$])
/// #let stack = column((
///   model-layer("h1", planes: 4, body: [$h_1$]),
///   model-layer("h2", planes: 4, body: [$h_2$]),
/// ))
/// #diagram(nodes: row((layer, stack), gap: 1.2))
/// ```
#let row(items, at: (0, 0), gap: 0.7, align: "center") = {
  let groups = clusters(items, "row")
  assert(gap >= 0, message: "Layout gap must be nonnegative")
  let bounds = groups.map(cluster-bounds)
  let widths = bounds.map(b => b.right - b.left)
  let heights = bounds.map(b => b.top - b.bottom)
  let total = widths.sum() + gap * (groups.len() - 1)
  let tallest = calc.max(..heights)
  let x = at.at(0) - total / 2
  let out = ()
  for (i, cluster) in groups.enumerate() {
    let b = bounds.at(i)
    let y = at.at(1) + if align == "center" { 0 }
      else if align == "top" { tallest / 2 - (b.top - b.bottom) / 2 }
      else if align == "bottom" { -tallest / 2 + (b.top - b.bottom) / 2 }
      else { panic("Unknown row alignment: " + align) }
    out += shift(cluster, x - b.left, y - (b.top + b.bottom) / 2)
    x += widths.at(i) + gap
  }
  out
}

/// Place nodes top to bottom and return the flattened, repositioned nodes.
/// Items may be single nodes or arrays produced by `row` or `column`.
/// `at` is the center of the complete column. `align` is `"center"` (default),
/// `"left"`, or `"right"` across the column.
#let column(items, at: (0, 0), gap: 0.7, align: "center") = {
  let groups = clusters(items, "column")
  assert(gap >= 0, message: "Layout gap must be nonnegative")
  let bounds = groups.map(cluster-bounds)
  let widths = bounds.map(b => b.right - b.left)
  let heights = bounds.map(b => b.top - b.bottom)
  let total = heights.sum() + gap * (groups.len() - 1)
  let widest = calc.max(..widths)
  let y = at.at(1) + total / 2
  let out = ()
  for (i, cluster) in groups.enumerate() {
    let b = bounds.at(i)
    let x = at.at(0) + if align == "center" { 0 }
      else if align == "left" { -widest / 2 + (b.right - b.left) / 2 }
      else if align == "right" { widest / 2 - (b.right - b.left) / 2 }
      else { panic("Unknown column alignment: " + align) }
    out += shift(cluster, x - (b.left + b.right) / 2, y - b.top)
    y -= heights.at(i) + gap
  }
  out
}

/// A background frame sized to enclose the given placed nodes.
/// Returns a `group` dictionary for `groups: (...)`. Only node geometry counts:
/// labels, annotations, and connections are excluded, so add `padding` when
/// they extend past the frame. Draw outer frames before inner frames.
///
/// ```typst
/// #let encoder = column((block("a", [$W x$]), block("b", [$sigma$])), gap: 0.5)
/// #diagram(nodes: encoder, groups: (frame(encoder, label: [Encoder]),))
/// ```
#let frame(nodes, label: none, padding: 0.45,
  fill: rgb("f5f7fa"), color: rgb("b0bdca"), label-color: rgb("536371"),
  dashed: false) = {
  let nodes = flatten-items(nodes)
  check-layout(nodes, "frame")
  assert(padding >= 0, message: "Frame padding must be nonnegative")
  let lefts = ()
  let rights = ()
  let bottoms = ()
  let tops = ()
  for n in nodes {
    let b = node-bounds(n)
    lefts.push(n.at.at(0) + b.left)
    rights.push(n.at.at(0) + b.right)
    bottoms.push(n.at.at(1) + b.bottom)
    tops.push(n.at.at(1) + b.top)
  }
  let (left, right) = (calc.min(..lefts), calc.max(..rights))
  let (bottom, top) = (calc.min(..bottoms), calc.max(..tops))
  group(label: label,
    at: ((left + right) / 2, (bottom + top) / 2),
    width: right - left + 2 * padding, height: top - bottom + 2 * padding,
    fill: fill, color: color, label-color: label-color, dashed: dashed)
}

/// The same scene as circuit, with optional nodes/groups and no required neurons.
#let diagram(..args) = circuit(..args)
