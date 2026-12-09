//! Host bridge for pages that embed VectorCraft and keep its files (ACowork, a file manager).
//! The messages and transports are `craft::web_host`'s, with the `vectorcraft:` prefix.
//!
//! - `?host=parent` / `data-host="page"`: same contract as the other Craft apps.
//! - `vectorcraft:ready` once listening; the host may send a file.
//! - `vectorcraft:open` `{ name, bytes }`: queued like `window.vectorcraft.openFile`.
//! - `vectorcraft:save` `{ name, saveAs, bytes }`: every save/export that would otherwise download.
//! - `vectorcraft:dirty` / `vectorcraft:failed` as elsewhere.
//!
//! In host mode there is no sample document; the host sends the file to edit.

use std::rc::Rc;

use craft::web_host::web::{FileData, Host, Message};
use vectorcraft_ui_egui::Inbox;

const APP: &str = "vectorcraft";

/// Largest host open, refused before copying (matches other Craft web hosts' order of magnitude).
const MAX_OPEN_BYTES: f64 = 512.0 * 1024.0 * 1024.0;

#[derive(Clone)]
pub struct Bridge {
    host: Rc<Host>,
    /// The name the host stored the last save under, when it says one: a Save As renamed
    /// the file there, or the host's library de-duplicated it.
    stored_as: Rc<std::cell::RefCell<Option<String>>>,
    /// Wakes the app for a repaint: a name arrives between frames.
    repaint: Rc<std::cell::RefCell<Option<egui::Context>>>,
}

impl Bridge {
    /// `None` when VectorCraft is not hosted (no parent / no `data-host="page"`).
    pub fn detect(canvas: &web_sys::HtmlCanvasElement) -> Option<Self> {
        let host = Host::connect(APP, canvas)?;
        let bridge =
            Self { host: Rc::new(host), stored_as: Rc::default(), repaint: Rc::default() };
        bridge.listen_stored_names(canvas);
        Some(bridge)
    }

    /// The host answers a save with `saved` and the name the file ended up with. The host
    /// crate's `Message::Saved` carries only the id, so the name is read from the event.
    fn listen_stored_names(&self, canvas: &web_sys::HtmlCanvasElement) {
        use wasm_bindgen::JsCast;
        let stored_as = self.stored_as.clone();
        let repaint = self.repaint.clone();
        let handler = wasm_bindgen::closure::Closure::<dyn FnMut(web_sys::Event)>::new(move |event: web_sys::Event| {
            let name = js_sys::Reflect::get(&event, &wasm_bindgen::JsValue::from_str("detail"))
                .ok()
                .and_then(|detail| js_sys::Reflect::get(&detail, &wasm_bindgen::JsValue::from_str("name")).ok())
                .and_then(|name| name.as_string())
                .unwrap_or_default();
            if !name.is_empty() {
                *stored_as.borrow_mut() = Some(name);
                if let Some(ctx) = repaint.borrow().as_ref() {
                    ctx.request_repaint();
                }
            }
        });
        let target: &web_sys::EventTarget = canvas.as_ref();
        // The canvas lives as long as the page: the listener has to as well.
        let _ = target.add_event_listener_with_callback(
            &craft::web_host::message_type(APP, "saved"),
            handler.as_ref().unchecked_ref(),
        );
        handler.forget();
    }

    /// The name the host stored the document under, handed to the app so its title follows.
    pub fn apply_host_name(&self, app: &mut vectorcraft_ui_egui::VectorcraftApp) {
        if let Some(name) = self.stored_as.borrow_mut().take() {
            app.apply_host_name(&name);
        }
    }

    pub fn post_ready(&self) {
        let _ = self.host.post_ready(env!("CARGO_PKG_VERSION"), false);
    }

    pub fn post_failed(&self, error: &str) {
        let _ = self.host.post_failed(error, None);
    }

    /// Hear `vectorcraft:open` and push into the page inbox the shell already drains.
    pub fn listen(&self, inbox: Inbox, ctx: egui::Context) {
        *self.repaint.borrow_mut() = Some(ctx.clone());
        let host = self.host.clone();
        self.host.listen(move |message| {
            let Message::Open { name, data } = message else { return };
            // The name is optional in the host message: an open without one is just "a file".
            let name = name.unwrap_or_default();
            let label = if name.is_empty() { "a file" } else { name.as_str() };
            if data.size() > MAX_OPEN_BYTES {
                log::warn!("host file {label} is over the open limit; not opened");
                let _ = host.post_failed(&format!("{label} is too large for VectorCraft's web build to open"), None);
                return;
            }
            let FileData::Bytes(array) = data else {
                log::warn!("host file came as a File; VectorCraft reads bytes only; not opened");
                return;
            };
            let name = if name.is_empty() { "Untitled.vectorcraft".into() } else { name };
            if let Ok(mut q) = inbox.lock() {
                q.push((name, array.to_vec()));
            }
            ctx.request_repaint();
        });
    }

    pub fn report_dirty(&self, dirty: bool) {
        self.host.post_dirty(dirty);
    }
}
