mod scene;
use gpui::{prelude::*, *};
use scene::{Cell, Ink, P, Scene, Shape, disk};
use std::io::Write;

#[derive(Clone, Copy, PartialEq)]
enum Pick {
    Cell(usize),
    Edge(usize),
}
#[derive(Clone, Copy)]
enum Drag {
    Pan(P),
    Move(usize, P),
    Tip(usize),
    Bend(usize),
}
#[derive(Clone, Copy, PartialEq)]
enum Tool {
    Select,
    Place(bool),
    Wire(bool),
}
struct Editor {
    scene: Scene,
    undo: Vec<Scene>,
    pick: Option<Pick>,
    drag: Option<Drag>,
    tool: Tool,
    offset: P,
    scale: f32,
    status: String,
}
fn pos(p: Point<Pixels>) -> P {
    P(p.x.into(), p.y.into())
}
fn center(w: &Window) -> P {
    let s = w.viewport_size();
    P(f32::from(s.width) / 2., f32::from(s.height) / 2.)
}
impl Editor {
    fn new() -> Self {
        Self {
            scene: Scene::demo(),
            undo: vec![],
            pick: Some(Pick::Cell(0)),
            drag: None,
            tool: Tool::Select,
            offset: P::default(),
            scale: 1.,
            status: String::new(),
        }
    }
    fn save(&mut self) {
        if self.undo.last() != Some(&self.scene) {
            if self.undo.len() == 100 {
                self.undo.remove(0);
            }
            self.undo.push(self.scene.clone())
        }
    }
    fn world(&self, p: P) -> P {
        (p - self.offset) * (1. / self.scale)
    }
    fn down(&mut self, screen: P) {
        self.status.clear();
        let p = self.world(screen);
        let near = |q: P| (p - q).len() * self.scale < 11.;
        let hit = self
            .scene
            .cells
            .iter()
            .rposition(|c| (p - c.pos).len() < 20_f32.max(10. / self.scale));
        if let Tool::Place(b) = self.tool {
            self.save();
            self.pick = Some(Pick::Cell(self.scene.cells.len()));
            self.scene.cells.push(Cell::new(p, b));
            self.tool = Tool::Select;
            return;
        }
        if let Tool::Wire(inhib) = self.tool {
            if let Some(i) = hit {
                if let Some(Pick::Cell(j)) = self.pick {
                    if i != j {
                        self.save();
                        self.scene.connect(j, i, inhib);
                        self.pick = Some(Pick::Edge(self.scene.edges.len() - 1));
                        self.tool = Tool::Select;
                    }
                } else {
                    self.pick = Some(Pick::Cell(i))
                }
            }
            return;
        }
        if let Some(Pick::Cell(i)) = self.pick {
            let c = &self.scene.cells[i];
            if near(c.pos + c.tip) {
                self.drag = Some(Drag::Tip(i));
                return;
            }
        }
        if let Some(i) = self
            .scene
            .edges
            .iter()
            .rposition(|e| near(self.scene.middle(e) + e.bend * 0.5))
        {
            self.pick = Some(Pick::Edge(i));
            self.drag = Some(Drag::Bend(i));
            return;
        }
        if let Some(i) = hit {
            self.pick = Some(Pick::Cell(i));
            self.drag = Some(Drag::Move(i, p - self.scene.cells[i].pos));
        } else {
            self.pick = None;
            self.drag = Some(Drag::Pan(screen - self.offset))
        }
    }
    fn motion(&mut self, screen: P) {
        let p = self.world(screen);
        match self.drag {
            Some(Drag::Pan(d)) => self.offset = screen - d,
            Some(Drag::Move(i, d)) => self.scene.cells[i].pos = p - d,
            Some(Drag::Tip(i)) => {
                let c = &mut self.scene.cells[i];
                let d = p - c.pos;
                c.tip = P(d.0.clamp(-200., 200.), d.1.clamp(-480., -55.))
            }
            Some(Drag::Bend(i)) => {
                let m = self.scene.middle(&self.scene.edges[i]);
                self.scene.edges[i].bend = (p - m) * 2.
            }
            None => {}
        }
    }
    fn command(&mut self, id: usize) {
        self.status.clear();
        self.drag = None;
        self.tool = Tool::Select;
        match id {
            1 | 2 => self.tool = Tool::Place(id == 2),
            3 | 4 => {
                self.tool = Tool::Wire(id == 4);
                self.pick = None
            }
            5 => {
                if let Some(Pick::Cell(i)) = self.pick {
                    self.save();
                    let mut c = self.scene.cells[i].clone();
                    c.pos = c.pos + P(100., 40.);
                    self.pick = Some(Pick::Cell(self.scene.cells.len()));
                    self.scene.cells.push(c)
                }
            }
            6 => {
                if let Some(item) = self.pick.take() {
                    self.save();
                    match item {
                        Pick::Cell(i) => self.scene.remove(i),
                        Pick::Edge(i) => {
                            self.scene.edges.remove(i);
                        }
                    }
                }
            }
            7 => {
                while let Some(scene) = self.undo.pop() {
                    if scene != self.scene {
                        self.scene = scene;
                        self.pick = None;
                        break;
                    }
                }
            }
            8 => {
                self.scale = 1.;
                self.offset = P::default()
            }
            9 => {
                self.status = match export(&self.scene) {
                    Ok(file) => format!("Saved {file}"),
                    Err(e) => format!("Export failed • {e}"),
                }
            }
            _ => {}
        }
    }
}
fn export(scene: &Scene) -> std::io::Result<String> {
    let dir = std::env::home_dir()
        .ok_or_else(|| std::io::Error::other("Home directory unavailable"))?
        .join("Neurona");
    std::fs::create_dir_all(&dir)?;
    export_to(scene, &dir)
}
fn export_to(scene: &Scene, dir: &std::path::Path) -> std::io::Result<String> {
    let data = scene.svg();
    for n in 1..=9999 {
        let name = dir.join(format!("neurona-{n:03}.svg"));
        match std::fs::File::create_new(&name) {
            Ok(mut f) => {
                f.write_all(data.as_bytes())?;
                f.sync_all()?;
                return Ok(name.display().to_string());
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(std::io::Error::other("No free export name"))
}

fn paint(window: &mut Window, ink: &[Ink], origin: P, zoom: f32) {
    let screen = |p: P| {
        let v = origin + p * zoom;
        point(px(v.0), px(v.1))
    };
    for Ink(shape, color, width) in ink {
        let mut pen = if matches!(shape, Shape::Solid(_)) {
            PathBuilder::fill()
        } else {
            PathBuilder::stroke(px(width * zoom))
        };
        match shape {
            Shape::Quad(a, b, c) => {
                pen.move_to(screen(*a));
                pen.curve_to(screen(*c), screen(*b))
            }
            Shape::Solid(v) | Shape::Line(v) => {
                pen.move_to(screen(v[0]));
                for p in &v[1..] {
                    pen.line_to(screen(*p))
                }
                if matches!(shape, Shape::Solid(_)) {
                    pen.close()
                }
            }
        }
        if let Ok(path) = pen.build() {
            window.paint_path(path, rgb(*color))
        }
    }
}
impl Render for Editor {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let zoom = self.scale;
        let origin = center(w) + self.offset;
        let mut ink = self.scene.ink();
        let mut handle = |p: P, active: bool| {
            ink.push(Ink(
                Shape::Solid(disk(p, if active { 7. / zoom } else { 5. / zoom })),
                if active { 0x008674 } else { 0x8ba6b7 },
                0.,
            ));
            ink.push(Ink(Shape::Solid(disk(p, 3. / zoom)), 0xffffff, 0.));
        };
        for (i, e) in self.scene.edges.iter().enumerate() {
            handle(
                self.scene.middle(e) + e.bend * 0.5,
                self.pick == Some(Pick::Edge(i)),
            )
        }
        if let Some(Pick::Cell(i)) = self.pick {
            let c = &self.scene.cells[i];
            handle(c.pos + c.tip, true);
            let mut ring = disk(c.pos, 23.);
            ring.push(ring[0]);
            ink.push(Ink(Shape::Line(ring), 0x008674, 1.5 / zoom));
        }
        let active = match self.tool {
            Tool::Select => 0,
            Tool::Place(b) => 1 + b as usize,
            Tool::Wire(b) => 3 + b as usize,
        };
        let hint = match self.tool {
            Tool::Place(_) => "Click to place a cell",
            Tool::Wire(_) if self.pick.is_none() => "Choose a source soma",
            Tool::Wire(_) => "Choose a different target soma",
            _ => {
                "Drag soma to move  ·  Tip to reshape  ·  Link handle to bend  ·  Drag background to pan  ·  Scroll to zoom"
            }
        };
        let status = if self.status.is_empty() {
            hint.to_string()
        } else {
            self.status.clone()
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(0xf6f8fa))
            .text_color(rgb(0x263e50))
            .text_size(px(13.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .px_4()
                    .h(px(58.))
                    .flex_shrink_0()
                    .bg(white())
                    .border_b_1()
                    .border_color(rgb(0xdce4e9))
                    .child(
                        div()
                            .mr_4()
                            .font_weight(FontWeight::BOLD)
                            .text_size(px(19.))
                            .child("neurona"),
                    )
                    .children(
                        [
                            "Select",
                            "+ Pyramidal",
                            "+ Basket",
                            "Excite",
                            "Inhibit",
                            "Duplicate",
                            "Delete",
                            "Undo",
                            "Reset view",
                            "Export SVG",
                        ]
                        .into_iter()
                        .enumerate()
                        .map(|(i, name)| {
                            div()
                                .id(i)
                                .cursor_pointer()
                                .rounded_md()
                                .px_2()
                                .py_2()
                                .when(i == active || i == 9, |d| {
                                    d.bg(rgb(if i == 9 { 0x007464 } else { 0x244864 }))
                                        .text_color(white())
                                })
                                .hover(|s| s.bg(rgb(0xdceeea)).text_color(rgb(0x184344)))
                                .child(name)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.command(i);
                                    cx.notify()
                                }))
                        }),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .overflow_hidden()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, e: &MouseDownEvent, w, cx| {
                            this.down(pos(e.position) - center(w));
                            if matches!(
                                this.drag,
                                Some(Drag::Move(..) | Drag::Tip(_) | Drag::Bend(_))
                            ) {
                                this.save()
                            }
                            cx.notify()
                        }),
                    )
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(|this, _, _, _| this.drag = None),
                    )
                    .on_mouse_up_out(
                        MouseButton::Left,
                        cx.listener(|this, _, _, _| this.drag = None),
                    )
                    .on_mouse_move(cx.listener(|this, e: &MouseMoveEvent, w, cx| {
                        if this.drag.is_some() && e.pressed_button == Some(MouseButton::Left) {
                            this.motion(pos(e.position) - center(w));
                            cx.notify()
                        }
                    }))
                    .on_scroll(cx.listener(|this, e: &ScrollEvent, w, cx| {
                        let p = pos(e.position) - center(w);
                        let before = this.world(p);
                        let dy = f32::from(e.delta.pixel_delta(px(24.)).y);
                        this.scale = (this.scale * (dy * 0.005).exp()).clamp(0.2, 5.);
                        this.offset = p - before * this.scale;
                        cx.notify()
                    }))
                    .child(
                        canvas(|_, _, _| {}, move |_, _, w, _| paint(w, &ink, origin, zoom))
                            .size_full(),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px_4()
                    .h(px(36.))
                    .flex_shrink_0()
                    .bg(white())
                    .text_size(px(12.))
                    .child(status)
                    .child(format!(
                        "{} cells    {} links    {:.0}%",
                        self.scene.cells.len(),
                        self.scene.edges.len(),
                        zoom * 100.
                    )),
            )
    }
}
fn main() {
    gpui_platform::application().run(|cx| {
        let bounds = Bounds::centered(None, size(px(1120.), px(760.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(980.), px(480.))),
                ..Default::default()
            },
            |_, cx| cx.new(|_| Editor::new()),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}

#[cfg(test)]
mod tests {
    use super::{Editor, P, Scene, Shape};
    #[test]
    fn create_connect_remove_and_undo() {
        let mut e = Editor::new();
        e.command(2);
        e.down(P(270., 90.));
        e.command(4);
        e.down(P(270., 90.));
        e.down(P(140., 5.));
        assert_eq!(e.scene.edges.len(), 3);
        assert!(e.scene.edges[2].inhibitory);
        e.down(P(-160., 55.));
        e.command(6);
        assert_eq!(e.scene.edges.len(), 1);
        assert_eq!((e.scene.edges[0].from, e.scene.edges[0].to), (1, 0));
        e.command(7);
        assert_eq!(e.scene.edges.len(), 3);
    }
    #[test]
    fn tip_and_bend_follow_pointer() {
        let mut e = Editor::new();
        e.down(P(-160., -129.));
        e.motion(P(-145., -180.));
        assert_eq!(e.scene.cells[0].tip, P(15., -235.));
        let edge = &e.scene.edges[0];
        e.down(e.scene.middle(edge) + edge.bend * 0.5);
        let target = P(50., 180.);
        e.motion(target);
        let Shape::Quad(a, b, c) = e.scene.ink()[0].0 else {
            panic!()
        };
        assert!(((a + b * 2. + c) * 0.25 - target).len() < 0.001);
    }
    #[test]
    fn export_is_independent_of_camera_and_selection() {
        let mut e = Editor::new();
        let svg = e.scene.svg();
        e.offset = P(120., 40.);
        e.scale = 3.;
        e.pick = None;
        assert_eq!(svg, e.scene.svg());
        assert!(svg.contains(" Q"));
        assert!(!svg.contains("NaN"));
        assert!(!Scene::default().svg().contains("inf"));
    }
    #[test]
    fn attached_links_move_with_soma() {
        let mut e = Editor::new();
        e.down(P(-160., 55.));
        e.motion(P(-90., 85.));
        let Shape::Quad(a, _, _) = e.scene.ink()[0].0 else {
            panic!()
        };
        assert_eq!(a, P(-90., 127.));
    }
}

#[cfg(test)]
#[::core::prelude::v1::test]
fn export_preserves_existing_files() {
    let dir = std::env::temp_dir().join(format!("neurona-export-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let first = dir.join("neurona-001.svg");
    std::fs::write(&first, "existing").unwrap();
    let scene = Scene::demo();
    let output = export_to(&scene, &dir).unwrap();
    assert_eq!(std::fs::read_to_string(first).unwrap(), "existing");
    assert_eq!(std::fs::read_to_string(output).unwrap(), scene.svg());
    std::fs::remove_dir_all(dir).unwrap();
}
