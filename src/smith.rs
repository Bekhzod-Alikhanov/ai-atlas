//! Orders reliefs from the Web Worker, one at a time and always the newest wish.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use terraces_core::Subject;
use wasm_bindgen::prelude::*;
use web_sys::{MessageEvent, Worker};

pub struct Smith {
    worker: Worker,
    busy: Cell<bool>,
    /// The worker could not be started; the page cuts the relief itself.
    broken: Cell<bool>,
    done: RefCell<Option<(Subject, Vec<u8>)>>,
}

impl Smith {
    pub fn start(wake: Rc<dyn Fn()>) -> Option<Rc<Self>> {
        let worker = Worker::new("/worker.js").ok()?;
        let me = Rc::new(Self { worker, busy: Cell::new(false), broken: Cell::new(false), done: RefCell::default() });
        let on_message = {
            let (me, wake) = (me.clone(), wake.clone());
            Closure::<dyn FnMut(MessageEvent)>::new(move |e: MessageEvent| {
                me.busy.set(false);
                match answer(&e.data()) {
                    Some(a) => *me.done.borrow_mut() = Some(a),
                    None => me.broken.set(true),
                }
                wake();
            })
        };
        me.worker.set_onmessage(Some(on_message.as_ref().unchecked_ref()));
        on_message.forget();
        let on_error = {
            let me = me.clone();
            Closure::<dyn FnMut()>::new(move || {
                me.broken.set(true);
                wake();
            })
        };
        me.worker.set_onerror(Some(on_error.as_ref().unchecked_ref()));
        on_error.forget();
        Some(me)
    }

    pub fn works(&self) -> bool {
        !self.broken.get()
    }

    pub fn ask(&self, s: Subject) {
        if self.busy.get() {
            return;
        }
        let [a, b, c] = s.poles;
        let order = js_sys::Array::of4(&(s.id as u32).into(), &a.into(), &b.into(), &c.into());
        if self.worker.post_message(&order).is_ok() {
            self.busy.set(true);
        } else {
            self.broken.set(true);
        }
    }

    pub fn take(&self) -> Option<(Subject, Vec<u8>)> {
        self.done.borrow_mut().take()
    }
}

fn answer(data: &JsValue) -> Option<(Subject, Vec<u8>)> {
    let list = data.dyn_ref::<js_sys::Array>()?;
    let n = |i| list.get(i).as_f64();
    let bytes = js_sys::Uint8Array::new(&list.get(4)).to_vec();
    Some((Subject { id: n(0)? as usize, poles: [n(1)?, n(2)?, n(3)?] }, bytes))
}
