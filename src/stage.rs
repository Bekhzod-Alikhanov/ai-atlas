//! The 3D stage: animation loop, camera and pointer. Loaded only after the page is readable.

use crate::motion::{Motion, Wish};
use crate::plan::LEADER_TINTS;
use crate::shared::{Shared, Tale, Target, View};
use crate::smith::Smith;
use crate::story;
use leptos::prelude::*;
use relief::camera::Camera;
use relief::{Relief, Scene, glam, props, to_ground};
use std::cell::RefCell;
use std::rc::Rc;
use terraces_core::{OFFICIAL, OFFICIAL_2025, Reform, Subject, Weights, centre_of, countries, leaders, lerp};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{HtmlCanvasElement, HtmlElement, PointerEvent, WheelEvent};

/// Page background, so the model stands on the page itself.
pub const GROUND: u32 = 0x12292e;
const BENCH_MS: f64 = 19_500.0;
/// How long the flat map stays before it rises, and how long the rise takes.
const HOLD_MS: f64 = 420.0;
const RISE_MS: f64 = 1900.0;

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
    shared: Rc<Shared>,
    tags: Vec<(String, HtmlElement)>,
    cam: Option<Camera>,
    /// Added by dragging and zooming.
    turn: [f32; 3],
    view: View,
    /// Which country stands here and how it changes.
    motion: Motion,
    /// Cuts the terrain of a sliding reform beside the page.
    smith: Option<Rc<Smith>>,
    /// Panels left and right of the free space.
    beside: [Option<web_sys::Element>; 2],
    origin: glam::Vec2,
    leader: f32,
    /// The goal on screen and how visible its glass is.
    goal: Option<usize>,
    glass: f32,
    /// Ground level of the pair and the level shown now.
    grounds: ([usize; 2], [f32; 2]),
    floor: Option<f32>,
    /// The flat map of the page rises into the relief once.
    intro: Option<f64>,
    plan: Option<web_sys::Element>,
    /// Several countries of a story stand on the stage.
    range: Option<Tale>,
    /// 0 while one stage is changed for another, 1 at rest.
    lift: f32,
    spread: f32,
    grow: f32,
    /// Marker of the story on its way from step to step.
    mark: Weights,
    range_floor: f32,
    last: Option<f64>,
    drawn: Option<(Scene, [Subject; 2], (u32, u32))>,
    running: bool,
    bench: Option<Bench>,
    /// Where the names of the leaders stand.
    firsts: Vec<Weights>,
}

#[derive(Default)]
struct Bench {
    from: Option<f64>,
    gaps: Vec<f64>,
    work: Vec<f64>,
}

type Loop = Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>>;

fn now() -> f64 {
    window().performance().map_or(0.0, |p| p.now())
}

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
    bench: bool,
    on_lost: Box<dyn Fn(String) + Send>,
) -> Result<String, BootError> {
    let relief = Relief::new(canvas.clone(), css_size(&canvas), only_webgl, GROUND, &LEADER_TINTS, on_lost)
        .await
        .map_err(BootError)?;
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
        shared: shared.clone(),
        tags: list,
        cam: None,
        turn: [0.0; 3],
        view: View::Relief,
        motion: Motion::default(),
        smith: None,
        beside: [".say", ".side"].map(|q| document().query_selector(q).ok().flatten()),
        origin: to_ground(OFFICIAL),
        leader: 0.0,
        goal: None,
        glass: 0.0,
        grounds: ([usize::MAX; 2], [80.0; 2]),
        floor: None,
        intro: None,
        plan: canvas.parent_element().and_then(|p| p.query_selector(".plan").ok().flatten()),
        range: None,
        lift: 1.0,
        spread: 0.0,
        grow: 0.0,
        mark: OFFICIAL,
        range_floor: 200.0,
        last: None,
        drawn: None,
        running: false,
        bench: bench.then(Bench::default),
        firsts: leaders(countries()).iter().map(|l| centre_of(&l.points)).collect(),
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
    stage.borrow_mut().smith = Smith::start(wake.clone());
    // The first picture is drawn and checked before the canvas is shown.
    // If it fails, the flat map simply stays.
    let check = stage.borrow().relief.begin_check();
    stage.borrow_mut().tick(now());
    Relief::end_check(check).await.map_err(BootError)?;
    stage.borrow_mut().running = false;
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

    // Start, last position and whether the pointer has travelled.
    let press = Rc::new(RefCell::new(None::<(f32, f32, f32)>));
    let on = |name: &str, f: Box<dyn FnMut(PointerEvent)>| {
        let c = Closure::wrap(f);
        let _ = canvas.add_event_listener_with_callback(name, c.as_ref().unchecked_ref());
        c.forget();
    };
    on("pointerdown", {
        let (press, stage, canvas) = (press.clone(), stage.clone(), canvas.clone());
        Box::new(move |e| {
            if e.button() != 0 {
                return;
            }
            let _ = canvas.set_pointer_capture(e.pointer_id());
            *press.borrow_mut() = Some((e.client_x() as f32, e.client_y() as f32, 0.0));
            stage.borrow().shared.touch();
            let hit = stage.borrow().plan_hit(&e);
            if let Some((shared, w)) = hit {
                shared.pick(w);
            }
        })
    });
    on("pointermove", {
        let (press, stage, wake) = (press.clone(), stage.clone(), wake.clone());
        Box::new(move |e| {
            let Some(p) = &mut *press.borrow_mut() else {
                return;
            };
            let (x, y) = (e.client_x() as f32, e.client_y() as f32);
            let (dx, dy) = (x - p.0, y - p.1);
            *p = (x, y, p.2 + dx.abs() + dy.abs());
            let hit = stage.borrow().plan_hit(&e);
            if let Some((shared, w)) = hit {
                return shared.pick(w);
            }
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
            let tapped = press.borrow_mut().take().is_some_and(|p| p.2 < 6.0);
            if tapped {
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

/// The same question as in the stylesheet, so both always agree on the layout.
fn narrow_page() -> bool {
    window().match_media("(max-width: 68rem)").ok().flatten().is_some_and(|m| m.matches())
}

fn ease(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

impl Stage {
    fn hit(&self, e: &PointerEvent) -> Option<Weights> {
        if self.range.is_some() {
            return None;
        }
        let r = self.canvas.get_bounding_client_rect();
        let at = glam::Vec2::new(
            ((f64::from(e.client_x()) - r.left()) / r.width()) as f32,
            ((f64::from(e.client_y()) - r.top()) / r.height()) as f32,
        );
        let (scene, ..) = self.drawn.as_ref()?;
        self.relief.pick(scene, at)
    }

    /// Seen from above the map works like paper: the marker follows the pointer.
    fn plan_hit(&self, e: &PointerEvent) -> Option<(Rc<Shared>, Weights)> {
        (self.view != View::Relief && e.buttons() & 1 == 1)
            .then(|| self.hit(e))
            .flatten()
            .map(|w| (self.shared.clone(), w))
    }

    /// Looking down so that the model covers the flat map of the page. `y` is the level that fits.
    fn over_plan(&self, y: f32) -> Camera {
        let c = self.canvas.get_bounding_client_rect();
        let p = self.plan.as_ref().map_or_else(|| c.clone(), |p| p.get_bounding_client_rect());
        let k = (p.width() / 1000.0).min(p.height() / 870.0);
        let centre = glam::Vec2::new(
            ((p.left() + p.width() / 2.0 - c.left()) / c.width()) as f32,
            ((p.top() + p.height() / 2.0 - c.top()) / c.height()) as f32,
        );
        Camera::over(centre, (440.0 * k / c.height()) as f32, y, 0.298)
    }

    /// Free space between the panels, from the left edge of the canvas. On narrow pages it is all free.
    fn free(&self, canvas: &web_sys::DomRect) -> (f64, f64) {
        let all = (0.0, canvas.width());
        if narrow_page() {
            return all;
        }
        let [say, side] = self.beside.each_ref().map(|e| e.as_ref().map(|e| e.get_bounding_client_rect()));
        let from = say.filter(|b| b.width() > 0.0).map_or(all.0, |b| b.right() - canvas.left());
        let to = side.filter(|b| b.width() > 0.0).map_or(all.1, |b| b.left() - canvas.left());
        if to - from > 200.0 { (from, to) } else { all }
    }

    fn goal(&self, t: &Target) -> Camera {
        let floor = self.floor.unwrap_or(80.0);
        let r = self.canvas.get_bounding_client_rect();
        let (from, to) = self.free(&r);
        // The names of the corners keep their size in pixels, so they get their room first.
        let (from, to) = if narrow_page() { (from, to) } else { (from + 70.0, to - 30.0) };
        // On a narrow page there is no spare width to come nearer during the walk.
        let (room, near) = if narrow_page() { (1.24, 0.0) } else { (1.03, 0.4) };
        let fit = (room / ((to - from) / r.height()) as f32).max(1.0);
        // The rod stands on the side of the state corner, so the model itself is a little off the middle.
        let lean = if t.focus == Some(2) { -0.03 } else { 0.0 };
        let side = ((from + to) / r.width()) as f32 - 1.0 + lean;
        match t.view {
            View::Relief => {
                let walked = ease(t.t) as f32;
                let you = to_ground(lerp(OFFICIAL, t.rim, t.t));
                // From the side of the engine to state edge: the drop runs left to right,
                // the same way as the profile under the model.
                // During a reform the camera faces the corner that grows most.
                let yaw = match t.focus {
                    None => -1.02 + 0.20 * walked,
                    Some(0) => -0.72,
                    Some(1) => -1.22,
                    Some(_) => 0.98,
                };
                Camera {
                    yaw: yaw + self.turn[0],
                    pitch: (0.52 - 0.10 * walked + self.turn[1]).clamp(0.10, 1.45),
                    dist: (5.2 - near * walked + (floor - 80.0) * 0.012) * fit * (1.0 + self.turn[2]),
                    target: glam::Vec3::new(you.x * 0.12, 0.36 + (floor - 80.0) * 0.004, 0.16 + you.y * 0.12),
                    shift: glam::Vec2::new(side, 0.0),
                    lens: 1.0,
                }
            }
            View::Above | View::Leaders => {
                let c = self.over_plan(relief::height(1.0, floor));
                Camera { dist: c.dist * (1.0 + self.turn[2]), ..c }
            }
        }
    }

    fn script(&mut self, ms: f64, t: Target) -> Target {
        let Some(b) = &mut self.bench else { return t };
        // Two seconds for the rise, then the story.
        let at = ms - *b.from.get_or_insert(ms) - 2300.0;
        let fr = terraces_core::find("France").unwrap_or(t.who);
        let us = terraces_core::find("United States").unwrap_or(t.who);
        let mut out = Target {
            who: us,
            rim: [1.0, 0.0, 0.0],
            t: ease(at / 4500.0),
            view: View::Relief,
            reform: None,
            focus: None,
            goal: None,
            walk: true,
            tale: None,
            still: false,
        };
        if at > 4500.0 {
            out.who = fr;
        }
        if at > 7700.0 {
            out.view = View::Leaders;
        }
        // The heaviest case: the terrain is rebuilt in every frame while a pillar slides.
        if at > 11_000.0 {
            let uz = terraces_core::find("Uzbekistan").unwrap_or(t.who);
            let r = Reform::none(uz);
            (out.who, out.view, out.t, out.focus, out.walk) = (uz, View::Relief, 0.0, Some(1), false);
            out.goal = terraces_core::find("Viet Nam");
            let up = ((at - 14_000.0) / 3000.0).clamp(0.0, 1.0);
            out.reform = Some(r.raise(1, r.pillars[1] + 45.0 * up).subject().poles);
        }
        if at + 2300.0 > BENCH_MS {
            let b = self.bench.take().unwrap_or_default();
            let stat = |mut v: Vec<f64>| {
                v.sort_by(f64::total_cmp);
                let q = |p: f64| v.get(((v.len() as f64 - 1.0) * p) as usize).copied().unwrap_or(0.0);
                format!(
                    r#"{{"n":{},"p50":{:.2},"p95":{:.2},"p99":{:.2},"max":{:.2}}}"#,
                    v.len(),
                    q(0.5),
                    q(0.95),
                    q(0.99),
                    q(1.0)
                )
            };
            let (w, h) = self.relief.size();
            let json = format!(
                r#"{{"backend":"{}","pixels":"{w}x{h}","frame_ms":{},"cpu_ms":{}}}"#,
                self.relief.backend(),
                stat(b.gaps),
                stat(b.work)
            );
            if let Some(root) = document().document_element() {
                let _ = root.set_attribute("data-bench", &json);
            }
        }
        out
    }

    /// Draws one frame. True while something still moves.
    fn tick(&mut self, ms: f64) -> bool {
        let started = now();
        let Some(target) = self.shared.target() else {
            self.running = false;
            return false;
        };
        let target = self.script(ms, target);
        let gap = self.last.map(|l| ms - l);
        let dt = (gap.unwrap_or(16.0) / 1000.0).clamp(0.0, 0.4) as f32;
        self.last = Some(ms);
        let size = css_size(&self.canvas);
        self.relief.resize(size.0, size.1);

        if target.view != self.view {
            self.view = target.view;
            self.turn = [0.0; 3];
        }
        let you = lerp(OFFICIAL, target.rim, target.t);
        // One country and a story take turns: the first sinks to a sheet, then the other rises.
        let (down, up) = if target.still { (1.0, 1.0) } else { (dt / 0.5, dt / 1.1) };
        if self.range.is_some() == target.tale.is_some() {
            self.lift = (self.lift + up).min(1.0);
            if target.tale.is_some() {
                self.range = target.tale;
                self.spread = (self.spread + up).min(1.0);
            }
        } else {
            self.lift = (self.lift - down).max(0.0);
            self.spread = (self.spread - down).max(0.0);
            if self.lift == 0.0 && self.spread == 0.0 {
                self.range = target.tale;
                match target.tale {
                    Some(t) => self.start_range(t),
                    // The country chosen in the meantime rises at once, not the one from before.
                    None => {
                        self.motion.jump(countries(), target.who);
                    }
                }
                if target.still {
                    (self.lift, self.spread) = (1.0, if target.tale.is_some() { 1.0 } else { 0.0 });
                }
            }
        }
        if let Some(tale) = self.range {
            return self.tick_range(ms, dt, &target, tale, size, gap, started);
        }

        let all = countries();
        let wish = Wish { who: target.who, reform: target.reform, still: target.still };
        let shot = self.motion.step(all, ms, f64::from(dt), &wish);
        if shot.begun {
            self.origin = to_ground(you);
        }
        let (old, new, melt) = (shot.old, shot.new, shot.melt);
        let gain = if shot.gain { 1.0 } else { 0.0 };
        // A sliding reform is cut beside the page; the last finished relief stays until the next one is ready.
        let helper = self.smith.clone().filter(|s| shot.gain && !target.still && s.works());
        if let Some(smith) = helper {
            if self.relief.shown().is_none_or(|[a, b]| a.id != old.id || b.id != old.id) {
                self.relief.set_subjects(old, old);
            }
            if let Some((s, vertices)) = smith.take().filter(|(s, _)| s.id == old.id) {
                self.relief.adopt(old, s, &vertices);
            }
            if self.relief.shown() != Some([old, new]) {
                smith.ask(new);
            }
        } else {
            self.relief.set_subjects(old, new);
        }
        let late = self.relief.shown() != Some([old, new]);
        if self.grounds.0 != [old.id, new.id] {
            // A reform never lowers a country, so the ground of the published one fits.
            let ground = |c: usize| f32::from(terraces_core::Terrain::single(all, c).floor(0));
            self.grounds = ([old.id, new.id], [ground(old.id), ground(new.id)]);
        }
        let floors = self.grounds.1;
        let floor = floors[0] + (floors[1] - floors[0]) * ease(f64::from(melt)) as f32;
        self.floor = Some(floor);

        let since = ms - *self.intro.get_or_insert(ms);
        let rise = if target.still { 1.0 } else { ease((since - HOLD_MS) / RISE_MS) as f32 };
        let flat = self.over_plan(0.0);
        let goal = if rise > 0.0 { self.goal(&target) } else { flat };
        let cam = self.cam.get_or_insert(if target.still { goal } else { flat });
        let rise = rise * ease(f64::from(self.lift)) as f32;
        let settled = target.still || (cam.near(&goal) && rise >= 1.0);
        if settled {
            *cam = goal;
        } else {
            cam.approach(&goal, 1.0 - (-dt * 3.4).exp());
        }
        let up = if target.view == View::Leaders { 1.0 } else { 0.0 };
        self.leader += (up - self.leader) * if target.still { 1.0 } else { 1.0 - (-dt * 3.0).exp() };
        let leader_done = (self.leader - up).abs() < 0.002;
        if leader_done {
            self.leader = up;
        }

        // One goal fades out before the next one fades in, and none stands over a melting country.
        let shown = target.goal.is_some() && target.goal == self.goal && !self.motion.melting();
        let clear = if shown { 1.0 } else { 0.0 };
        self.glass += (clear - self.glass) * if target.still { 1.0 } else { 1.0 - (-dt * 5.0).exp() };
        if (self.glass - clear).abs() < 0.01 {
            self.glass = clear;
        }
        if self.glass == 0.0 && self.goal != target.goal {
            self.goal = target.goal;
            self.relief.set_goal(self.goal);
            // The next frame starts the fade, or shows it at once when nothing should move.
            if target.still && self.goal.is_some() {
                self.glass = 1.0;
            }
        }
        let fading = self.glass != clear || self.goal != target.goal || (self.goal.is_some() && self.glass < 1.0);

        let scene = Scene {
            camera: *cam,
            melt,
            origin: self.origin,
            leader: self.leader,
            floor,
            rise,
            gain,
            glass: self.glass,
            spread: 0.0,
            rod: true,
            you,
            walk: (target.view != View::Leaders && target.walk).then_some((target.rim, target.t as f32)),
        };
        let key = (scene, self.relief.shown().unwrap_or([old, new]), size);
        if self.drawn != Some(key) {
            self.relief.draw(&scene);
            self.place_tags(&scene, target.view);
            self.drawn = Some(key);
        }
        if let Some(b) = &mut self.bench {
            if let Some(g) = gap {
                b.gaps.push(g);
            }
            b.work.push(now() - started);
        }
        self.running = !settled || !leader_done || shot.moving || late || fading || self.bench.is_some();
        self.running
    }

    /// Puts the countries of the story on the stage, each before and after the raise of its last step.
    fn start_range(&mut self, tale: Tale) {
        let who = &story::central_asia().countries;
        let pairs = who.iter().map(|&i| [Subject::from(i), story::raised(i).subject()]).collect();
        self.relief.set_range(pairs);
        let ground = |&i: &usize| terraces_core::Terrain::single(countries(), i).floor(0);
        self.range_floor = f32::from(who.iter().map(ground).max().unwrap_or(200));
        self.mark = tale.weights;
        self.grow = 0.0;
        self.turn = [0.0; 3];
    }

    fn range_goal(&self, tale: &Tale) -> Camera {
        let r = self.canvas.get_bounding_client_rect();
        let narrow = narrow_page();
        // The text stands on the left of a wide screen.
        let text = if narrow { 0.0 } else { 440.0 };
        let room = ((r.width() - text) / r.height()) as f32;
        let lens = 2.0 * (relief::camera::FOV / 2.0).tan();
        let yaw = match tale.corner {
            None => -0.30,
            Some(0) => 0.04,
            Some(1) => -0.62,
            Some(_) => 0.62,
        };
        Camera {
            yaw: yaw + self.turn[0],
            pitch: (0.50 + self.turn[1]).clamp(0.12, 1.3),
            dist: (if narrow { 8.4 } else { 10.0 } / (lens * room)).max(5.2 / lens) * (1.0 + self.turn[2]),
            target: glam::Vec3::new(if narrow { 0.0 } else { -0.3 }, 1.08, 0.0),
            shift: glam::Vec2::new((text / r.width()) as f32, 0.0),
            lens: 1.0,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn tick_range(
        &mut self,
        ms: f64,
        dt: f32,
        target: &Target,
        tale: Tale,
        size: (u32, u32),
        gap: Option<f64>,
        started: f64,
    ) -> bool {
        let since = ms - *self.intro.get_or_insert(ms);
        let intro = if target.still { 1.0 } else { ease((since - HOLD_MS) / RISE_MS) as f32 };
        let rise = intro * ease(f64::from(self.lift)) as f32;
        let k = if target.still { 1.0 } else { 1.0 - (-f64::from(dt) * 4.5).exp() };
        self.mark = lerp(self.mark, tale.weights, k);
        if self.mark.iter().zip(tale.weights).all(|(a, b)| (a - b).abs() < 0.002) {
            self.mark = tale.weights;
        }
        let full = if tale.raise { 1.0 } else { 0.0 };
        let step = if target.still { 1.0 } else { dt / 2.2 };
        self.grow += (full - self.grow).clamp(-step, step);

        let goal = if target.tale.is_some() { self.range_goal(&tale) } else { self.goal(target) };
        let cam = self.cam.get_or_insert(goal);
        let settled = target.still || cam.near(&goal);
        if settled {
            *cam = goal;
        } else {
            cam.approach(&goal, 1.0 - (-dt * 3.0).exp());
        }
        let scene = Scene {
            camera: *cam,
            melt: self.grow,
            origin: glam::Vec2::new(0.0, 0.0),
            leader: 0.0,
            floor: self.range_floor,
            rise,
            gain: if self.grow > 0.0 { 1.0 } else { 0.0 },
            glass: 0.0,
            spread: ease(f64::from(self.spread)) as f32,
            rod: !narrow_page(),
            you: self.mark,
            walk: None,
        };
        let nobody = Subject { id: usize::MAX, poles: [0.0; 3] };
        let key = (scene, [nobody; 2], size);
        if self.drawn != Some(key) {
            self.relief.draw(&scene);
            self.place_range_tags(&scene);
            self.drawn = Some(key);
        }
        if let Some(b) = &mut self.bench {
            b.gaps.extend(gap);
            b.work.push(now() - started);
        }
        let moving = !settled
            || rise < 1.0
            || self.spread < 1.0
            || self.mark != tale.weights
            || self.grow != full
            || target.tale.is_none();
        self.running = moving || self.bench.is_some();
        self.running
    }

    fn place_range_tags(&self, s: &Scene) {
        let calm = s.spread > 0.95 && s.rise > 0.9;
        // The corners are named once, on the middle relief of the front row.
        let corner = |i: usize| {
            let p = relief::CORNERS[i] * 1.16 + relief::SEATS[3] * s.spread;
            relief::on_ground(p, if i == 0 { 0.0 } else { 0.12 })
        };
        for (tag, e) in &self.tags {
            let at = match tag.as_str() {
                "state" => Some(corner(0)),
                "engine" => Some(corner(1)),
                "resilience" => Some(corner(2)),
                t if t.starts_with("rod-") => {
                    let rank: f32 = t[4..].parse().unwrap_or(1.0);
                    (rank <= s.floor)
                        .then(|| relief::on_ground(props::range_rod(s.camera.yaw), relief::height(rank, s.floor)))
                }
                t if t.starts_with("seat-") => {
                    let i: usize = t[5..].parse().unwrap_or(0);
                    self.relief.above_seat(s, i, props::RANGE_PIN + 0.13)
                }
                _ => None,
            };
            self.put_tag(e, s, at.filter(|_| calm), if tag.starts_with("seat-") { 60.0 } else { 0.0 });
        }
    }

    /// Moves a label to a point of the scene, or hides it.
    fn put_tag(&self, e: &HtmlElement, s: &Scene, at: Option<glam::Vec3>, margin: f64) {
        let r = self.canvas.get_bounding_client_rect();
        let style = e.style();
        match at.and_then(|p| self.relief.project(s, p)) {
            Some(p) => {
                let (mut x, y) = (f64::from(p.x) * r.width(), f64::from(p.y) * r.height());
                // `margin` keeps a label inside the stage.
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

    fn place_tags(&self, s: &Scene, view: View) {
        let edge = |i: usize| {
            let mut w = [0.0; 3];
            w[i] = 1.0;
            w
        };
        let relief_now = view == View::Relief;
        // The name of the left corner never slides under the left panel.
        let edge_room = if narrow_page() { 38.0 } else { self.free(&self.canvas.get_bounding_client_rect()).0 + 56.0 };
        // Names stand just outside their corners.
        let beside = |i: usize| {
            let p = self.relief.above(s, edge(i), 0.0);
            glam::Vec3::new(p.x * 1.09, p.y + 0.05, p.z * 1.09)
        };
        for (tag, e) in &self.tags {
            let relief_view = view == View::Relief;
            let at = match tag.as_str() {
                "state" if relief_view => Some(relief::on_ground(props::rod(), 0.0)),
                "state" => Some(self.relief.above(s, edge(0), 0.0)),
                "engine" if relief_view => Some(beside(1)),
                "resilience" if relief_view => Some(beside(2)),
                "engine" => Some(self.relief.above(s, edge(1), 0.0)),
                "resilience" => Some(self.relief.above(s, edge(2), 0.0)),
                "published" => {
                    Some(self.relief.above(s, OFFICIAL, if relief_view { props::POLE * s.rise + 0.03 } else { 0.0 }))
                }
                "split-2025" => (view == View::Above).then(|| self.relief.above(s, OFFICIAL_2025, 0.0)),
                "you" => ((s.you != OFFICIAL || s.gain > 0.0) && view != View::Leaders)
                    .then(|| self.relief.above(s, s.you, props::PIN * s.rise + 0.07)),
                "goal" if s.glass > 0.5 => match view {
                    // On the rim that faces the camera.
                    View::Relief => {
                        let rim = if s.camera.yaw > 0.3 { [0.5, 0.0, 0.5] } else { [0.58, 0.42, 0.0] };
                        self.relief.above_goal(s, rim, 0.06)
                    }
                    // In the middle of the ground it still holds.
                    _ => self.goal.and_then(|g| {
                        let now = self.motion.subject().unwrap_or(Subject::from(g));
                        let area = terraces_core::ahead_area(&Subject::from(g), &now);
                        (area.share > 0.03).then(|| self.relief.above(s, centre_of(&area.points), 0.0))
                    }),
                },
                t if t.starts_with("rod-") => {
                    let rank: f32 = t[4..].parse().unwrap_or(1.0);
                    (relief_view && s.rise > 0.9 && rank <= s.floor)
                        .then(|| relief::on_ground(props::rod(), relief::height(rank, s.floor)))
                }
                t if t.starts_with("first-") => {
                    let i: usize = t[6..].parse().unwrap_or(0);
                    (view == View::Leaders && s.leader > 0.6)
                        .then(|| self.firsts.get(i).map(|w| self.relief.above(s, *w, 0.0)))
                        .flatten()
                }
                _ => None,
            };
            self.put_tag(e, s, at, if tag == "engine" && relief_now { edge_room } else { 0.0 });
        }
        self.part_tags();
    }

    /// The mark with the rank may come close to the name of a corner. The name steps aside.
    fn part_tags(&self) {
        let find = |name: &str| self.tags.iter().find(|(t, _)| t == name).map(|(_, e)| e);
        let (Some(name), Some(mark)) = (find("resilience"), find("you")) else { return };
        let _ = name.style().set_property("margin-left", "0");
        if mark.style().get_property_value("opacity").is_ok_and(|o| o != "1") {
            return;
        }
        let (a, b) = (name.get_bounding_client_rect(), mark.get_bounding_client_rect());
        let apart =
            a.left() > b.right() + 6.0 || a.right() + 6.0 < b.left() || a.top() > b.bottom() || a.bottom() < b.top();
        if !apart {
            let _ = name.style().set_property("margin-left", &format!("{:.0}px", b.right() + 6.0 - a.left()));
        }
    }
}
