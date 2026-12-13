# Neurona desktop prototype

Run `cargo run --locked` from the repository root with rustup and the
[GPUI platform dependencies](https://gpui.rs/docs/installation/).
The build uses runtime shaders on macOS and enables Wayland and X11 on Linux.
Run `cargo test --locked` to check scene edits and SVG export.

The editor opens with two connected cells. Choose a cell type and click
the canvas to place another. Choose Excite or Inhibit, then click the source
and target somas in order. Select cancels placement or connection mode.

Drag a soma to move it. Drag the green tip of a selected cell to reshape its
upper arbor. Drag the small circle on a connection to bend it. Delete removes
the selected connection or the selected cell and its links. Duplicate copies
one cell without its links. Undo keeps up to 100 scene snapshots.

Drag empty space to pan and scroll to zoom around the pointer. Reset view
restores the original camera. Export SVG writes a new numbered file in the
Neurona folder under your home directory. The SVG excludes editing handles
and includes the whole drawing regardless of zoom.

Edits live in memory. Export before closing. This prototype cannot reopen
SVGs or save editable projects. The cells are schematic and connections
run from the axon stub toward the target soma.
