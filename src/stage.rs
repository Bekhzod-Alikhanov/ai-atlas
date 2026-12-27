//! The 3D stage: animation loop, camera and pointer. Loaded only when a visitor asks for the relief.

use crate::motion::Motion;
use crate::shared::{Shared, Target};
use atlas_core::{OFFICIAL, Subject, Terrain, Weights, countries, lerp};
use leptos::prelude::*;
use relief::camera::Camera;
use relief::{Relief, Scene, glam, props, to_ground};
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{HtmlCanvasElement, HtmlElement, PointerEvent, WheelEvent};

/// How long the flat map stays before it rises, and how long the rise takes.
const HOLD_MS: f64 = 250.0;
const RISE_MS: f64 = 1700.0;

#[derive(Debug, Clone)]
pub struct BootError(pub String);

impl From<leptos::wasm_split::SplitLoaderError> for BootError {
    fn from(e: leptos::wasm_split::SplitLoaderError) -> Self {
        Self(format!("{e:?}"))
    }
}

struct Stage {
    relief: Relief,
    canvas: HtmlCanvasElement,
    /// The flat map of the page. The model starts exactly over it.
    plan: Option<web_sys::Element>,
    shared: Rc<Shared>,
    tags: Vec<(String, HtmlElement)>,
    cam: Option<Camera>,
    /// Added by dragging and zooming.
    turn: [f32; 3],
    motion: Motion,
    origin: glam::Vec2,
    /// Ground level of the pair and the level shown now.
    grounds: ([usize; 2], [f32; 2]),
    floor: Option<f32>,
    /// When the map began to rise.
    intro: Option<f64>,
    last: Option<f64>,
    drawn: Option<(Scene, [Subject; 2], (u32, u32))>,
    running: bool,
}

type Loop = Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>>;

fn css_size(c: &HtmlCanvasElement) -> (u32, u32) {
    let dpr = window().device_pixel_ratio().min(2.0);
    let r = c.get_bounding_client_rect();
    ((r.width() * dpr).round() as u32, (r.height() * dpr).round() as u32)
}

/// Starts the stage and returns the name of the graphics backend.
#[lazy(fallible)]
pub async fn boot(
    canvas: HtmlCanvasElement,
    tags: HtmlElement,
    shared: Rc<Shared>,
    only_webgl: bool,
    on_lost: Box<dyn Fn(String) + Send>,
) -> Result<String, BootError> {
    let relief = Relief::new(canvas.clone(), css_size(&canvas), only_webgl, on_lost).await.map_err(BootError)?;
    let name = format!("{} {}", relief.backend(), relief.adapter()).trim().to_string();
    let mut list = Vec::new();
    let kids = tags.children();
    for i in 0..kids.length() {
        if let Some(e) = kids.item(i).and_then(|e| e.dyn_into::<HtmlElement>().ok()) {
            list.push((e.get_attribute("data-tag").unwrap_or_default(), e));
        }
    }
    let stage = Rc::new(RefCell::new(Stage {
        relief,
        canvas: canvas.clone(),
        plan: canvas.parent_element().and_then(|p| p.query_selector(".plan").ok().flatten()),
        shared: shared.clone(),
        tags: list,
        cam: None,
        turn: [0.0; 3],
        motion: Motion::default(),
        origin: to_ground(OFFICIAL),
        grounds: ([usize::MAX; 2], [80.0; 2]),
        floor: None,
        intro: None,
        last: None,
        drawn: None,
        running: false,
    }));

    let tick: Loop = Rc::default();
    let frame = {
        let (stage, tick) = (stage.clone(), tick.clone());
        Closure::new(move |ms: f64| {
            let more = stage.borrow_mut().tick(ms);
            if more {
                request(&tick);
            }
        })
    };
    *tick.borrow_mut() = Some(frame);
    let wake: Rc<dyn Fn()> = {
        let (stage, tick) = (stage.clone(), tick.clone());
        Rc::new(move || {
            // While a frame is being drawn the loop decides by itself whether to go on.
            if let Ok(mut s) = stage.try_borrow_mut()
                && !s.running
            {
                s.running = true;
                s.last = None;
                request(&tick);
            }
        })
    };
    *shared.wake.borrow_mut() = Some(Box::new({
        let wake = wake.clone();
        move || wake()
    }));
    listen(&canvas, &stage, &wake);
    // The first picture is drawn and checked before the canvas is shown.
    // If it fails, the flat map simply stays.
    let check = stage.borrow().relief.begin_check();
    stage.borrow_mut().tick(window().performance().map_or(0.0, |p| p.now()));
    Relief::end_check(check).await.map_err(BootError)?;
    stage.borrow_mut().running = false;
    stage.borrow_mut().intro = None;
    wake();
    Ok(name)
}

fn request(tick: &Loop) {
    if let Some(c) = &*tick.borrow() {
        let _ = window().request_animation_frame(c.as_ref().unchecked_ref());
    }
}

fn listen(canvas: &HtmlCanvasElement, stage: &Rc<RefCell<Stage>>, wake: &Rc<dyn Fn()>) {
    let resize = Closure::<dyn FnMut()>::new({
        let wake = wake.clone();
        move || wake()
    });
    if let Ok(o) = web_sys::ResizeObserver::new(resize.as_ref().unchecked_ref()) {
        o.observe(canvas);
        std::mem::forget(o);
    }
    resize.forget();

    // Last position and how far the pointer has travelled.
    let press = Rc::new(RefCell::new(None::<(f32, f32, f32)>));
    let on = |name: &str, f: Box<dyn FnMut(PointerEvent)>| {
        let c = Closure::wrap(f);
        let _ = canvas.add_event_listener_with_callback(name, c.as_ref().unchecked_ref());
        c.forget();
    };
    on("pointerdown", {
        let (press, canvas) = (press.clone(), canvas.clone());
        Box::new(move |e| {
            if e.button() == 0 {
                let _ = canvas.set_pointer_capture(e.pointer_id());
                *press.borrow_mut() = Some((e.client_x() as f32, e.client_y() as f32, 0.0));
            }
        })
    });
    on("pointermove", {
        let (press, stage, wake) = (press.clone(), stage.clone(), wake.clone());
        Box::new(move |e| {
            let Some(p) = &mut *press.borrow_mut() else { return };
            let (x, y) = (e.client_x() as f32, e.client_y() as f32);
            let (dx, dy) = (x - p.0, y - p.1);
            *p = (x, y, p.2 + dx.abs() + dy.abs());
            {
                let mut s = stage.borrow_mut();
                s.turn[0] -= dx * 0.006;
                s.turn[1] = (s.turn[1] + dy * 0.004).clamp(-0.42, 0.95);
            }
            wake();
        })
    });
    on("pointerup", {
        let (press, stage) = (press.clone(), stage.clone());
        Box::new(move |e| {
            // A tap without a drag puts the marker there.
            if press.borrow_mut().take().is_some_and(|p| p.2 < 6.0) {
                let hit = {
                    let s = stage.borrow();
                    s.hit(&e).map(|w| (s.shared.clone(), w))
                };
                if let Some((shared, w)) = hit {
                    shared.pick(w);
                }
            }
        })
    });
    on("pointercancel", Box::new(move |_| *press.borrow_mut() = None));

    // Plain scrolling belongs to the page. Pinch and Ctrl + wheel zoom the model.
    let zoom = Closure::<dyn FnMut(WheelEvent)>::new({
        let (stage, wake) = (stage.clone(), wake.clone());
        move |e: WheelEvent| {
            if e.ctrl_key() {
                e.prevent_default();
                let mut s = stage.borrow_mut();
                s.turn[2] = (s.turn[2] + e.delta_y() as f32 * 0.002).clamp(-0.55, 0.45);
                drop(s);
                wake();
            }
        }
    });
    let opts = web_sys::AddEventListenerOptions::new();
    opts.set_passive(false);
    let _ = canvas.add_event_listener_with_callback_and_add_event_listener_options(
        "wheel",
        zoom.as_ref().unchecked_ref(),
        &opts,
    );
    zoom.forget();
}

fn ease(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

impl Stage {
    fn hit(&self, e: &PointerEvent) -> Option<Weights> {
        let r = self.canvas.get_bounding_client_rect();
        let at = glam::Vec2::new(
            ((f64::from(e.client_x()) - r.left()) / r.width()) as f32,
            ((f64::from(e.client_y()) - r.top()) / r.height()) as f32,
        );
        let (scene, ..) = self.drawn.as_ref()?;
        self.relief.pick(scene, at)
    }

    /// Looking down so that the model covers the flat map of the page.
    fn over_plan(&self) -> Camera {
        let c = self.canvas.get_bounding_client_rect();
        let p = self.plan.as_ref().map_or_else(|| c.clone(), |p| p.get_bounding_client_rect());
        let k = (p.width() / 1000.0).min(p.height() / 870.0);
        let centre = glam::Vec2::new(
            ((p.left() + p.width() / 2.0 - c.left()) / c.width()) as f32,
            ((p.top() + p.height() / 2.0 - c.top()) / c.height()) as f32,
        );
        Camera::over(centre, (440.0 * k / c.height()) as f32, 0.0, 0.298)
    }

    fn side_view(&self, t: &Target) -> Camera {
        let floor = self.floor.unwrap_or(80.0);
        let r = self.canvas.get_bounding_client_rect();
        // The names of the corners need room beside the model.
        let fit = (1.42 / (r.width() / r.height()) as f32).max(1.0);
        let you = to_ground(lerp(OFFICIAL, t.rim, t.t));
        Camera {
            yaw: -0.92 + self.turn[0],
            pitch: (0.50 + self.turn[1]).clamp(0.10, 1.45),
            dist: (4.5 + (floor - 80.0) * 0.012) * fit * (1.0 + self.turn[2]),
            target: glam::Vec3::new(you.x * 0.08, 0.40 + (floor - 80.0) * 0.004, 0.16 + you.y * 0.08),
            shift: glam::Vec2::ZERO,
            lens: 1.0,
        }
    }

    /// Draws one frame. True while something still moves.
    fn tick(&mut self, ms: f64) -> bool {
        let Some(target) = self.shared.target().filter(|t| t.up) else {
            // The flat map is shown; the next rise starts from it again.
            (self.running, self.intro, self.cam, self.turn) = (false, None, None, [0.0; 3]);
            return false;
        };
        let dt = (self.last.map_or(16.0, |l| ms - l) / 1000.0).clamp(0.0, 0.4) as f32;
        self.last = Some(ms);
        let size = css_size(&self.canvas);
        self.relief.resize(size.0, size.1);

        let all = countries();
        let you = lerp(OFFICIAL, target.rim, target.t);
        let shot = self.motion.step(all, ms, target.who, target.still);
        if shot.begun {
            self.origin = to_ground(you);
        }
        let (old, new) = (shot.old, shot.new);
        self.relief.set_subjects(old, new);
        if self.grounds.0 != [old.id, new.id] {
            let ground = |c: usize| f32::from(Terrain::single(all, c).floor(0));
            self.grounds = ([old.id, new.id], [ground(old.id), ground(new.id)]);
        }
        let floors = self.grounds.1;
        let floor = floors[0] + (floors[1] - floors[0]) * ease(f64::from(shot.melt)) as f32;
        self.floor = Some(floor);

        let since = ms - *self.intro.get_or_insert(ms);
        let rise = if target.still { 1.0 } else { ease((since - HOLD_MS) / RISE_MS) as f32 };
        let flat = self.over_plan();
        let goal = if rise > 0.0 { self.side_view(&target) } else { flat };
        let cam = self.cam.get_or_insert(if target.still { goal } else { flat });
        let settled = target.still || (cam.near(&goal) && rise >= 1.0);
        if settled {
            *cam = goal;
        } else {
            cam.approach(&goal, 1.0 - (-dt * 3.4).exp());
        }
        let scene = Scene {
            camera: *cam,
            melt: shot.melt,
            origin: self.origin,
            floor,
            rise,
            you,
            walk: Some((target.rim, target.t as f32)),
            wall: target.wall,
        };
        let key = (scene, [old, new], size);
        if self.drawn != Some(key) {
            self.relief.draw(&scene);
            self.place_tags(&scene);
            self.drawn = Some(key);
        }
        self.running = !settled || shot.moving;
        self.running
    }

    /// Moves a label to a point of the scene, or hides it. `margin` keeps it inside the stage.
    fn put_tag(&self, e: &HtmlElement, s: &Scene, at: Option<glam::Vec3>, margin: f64) {
        let r = self.canvas.get_bounding_client_rect();
        let style = e.style();
        match at.and_then(|p| self.relief.project(s, p)) {
            Some(p) => {
                let (mut x, y) = (f64::from(p.x) * r.width(), f64::from(p.y) * r.height());
                if margin > 0.0 {
                    x = x.clamp(margin, (r.width() - margin).max(margin));
                }
                let _ = style.set_property("transform", &format!("translate({x:.1}px,{y:.1}px)"));
                let _ = style.set_property("opacity", "1");
            }
            None => {
                let _ = style.set_property("opacity", "0");
            }
        }
    }

    fn place_tags(&self, s: &Scene) {
        // Names stand just outside their corners.
        let beside = |i: usize| {
            let p = self.relief.above(s, std::array::from_fn(|k| if k == i { 1.0 } else { 0.0 }), 0.0);
            glam::Vec3::new(p.x * 1.09, p.y + 0.05, p.z * 1.09)
        };
        let calm = s.rise > 0.9;
        for (tag, e) in &self.tags {
            let half = f64::from(e.offset_width()) / 2.0 + 4.0;
            let (at, margin) = match tag.as_str() {
                "corner-0" => (Some(relief::on_ground(props::rod() + glam::Vec2::new(0.0, 0.05), -0.10)), half),
                "corner-1" => (Some(beside(1)), half),
                "corner-2" => (Some(beside(2)), half),
                "published" => (Some(self.relief.above(s, OFFICIAL, props::POLE * s.rise + 0.03)), half),
                "you" => {
                    (Some(self.relief.above(s, s.you, props::PIN * s.rise + 0.09)).filter(|_| s.you != OFFICIAL), half)
                }
                t => {
                    let rank: f32 = t.strip_prefix("rod-").and_then(|r| r.parse().ok()).unwrap_or(f32::MAX);
                    let there = relief::on_ground(props::rod(), relief::height(rank, s.floor));
                    ((rank <= s.floor).then_some(there), 0.0)
                }
            };
            self.put_tag(e, s, at.filter(|_| calm), margin);
        }
        self.part_tags();
    }

    /// Labels step aside until none covers another. The first in the list keep their places.
    fn part_tags(&self) {
        let mut taken: Vec<[f64; 4]> = Vec::new();
        let stage = self.canvas.get_bounding_client_rect();
        for name in ["you", "corner-0", "corner-1", "corner-2", "published"] {
            let Some((_, e)) = self.tags.iter().find(|(t, _)| t == name) else { continue };
            let style = HtmlElement::style(e);
            let _ = style.set_property("margin", "0");
            if style.get_property_value("opacity").is_ok_and(|o| o != "1") {
                continue;
            }
            let r = e.get_bounding_client_rect();
            let (w, h) = (r.width(), r.height());
            let at = |(x, y): (f64, f64)| {
                [r.left() + x * w - 2.0, r.top() + y * h - 1.0, r.right() + x * w + 2.0, r.bottom() + y * h + 1.0]
            };
            let free = |b: &[f64; 4]| {
                b[0] >= stage.left()
                    && b[2] <= stage.right()
                    && b[1] >= stage.top()
                    && taken.iter().all(|t| b[0].max(t[0]) >= b[2].min(t[2]) || b[1].max(t[1]) >= b[3].min(t[3]))
            };
            const TRY: [(f64, f64); 9] = [
                (0.0, 0.0),
                (0.0, -1.0),
                (0.0, 1.0),
                (0.75, 0.0),
                (-0.75, 0.0),
                (0.0, -2.0),
                (0.75, -1.0),
                (-0.75, -1.0),
                (0.0, 2.0),
            ];
            let Some(step) = TRY.into_iter().find(|t| free(&at(*t))) else {
                // No room: the key under the model names the flag anyway.
                let _ = style.set_property("opacity", "0");
                continue;
            };
            let _ = style.set_property("margin", &format!("{:.0}px 0 0 {:.0}px", step.1 * h, step.0 * w));
            let mut own = at(step);
            if name == "you" {
                // The pin stands right under its number.
                own[3] += h;
            }
            taken.push(own);
        }
    }
}
