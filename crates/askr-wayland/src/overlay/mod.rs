//! Real Wayland `wlr-layer-shell` overlay built on `smithay-client-toolkit` 0.21 and `calloop`.

use std::collections::VecDeque;
use std::io::Read;

use smithay_client_toolkit::compositor::{CompositorHandler, CompositorState};
use smithay_client_toolkit::data_device_manager::data_device::{DataDevice, DataDeviceHandler};
use smithay_client_toolkit::data_device_manager::data_offer::{DataOfferHandler, DragOffer};
use smithay_client_toolkit::data_device_manager::data_source::DataSourceHandler;
use smithay_client_toolkit::data_device_manager::{DataDeviceManagerState, WritePipe};
use smithay_client_toolkit::output::{OutputHandler, OutputState};
use smithay_client_toolkit::reexports::calloop::EventLoop;
use smithay_client_toolkit::reexports::calloop::ping::{Ping, make_ping};
use smithay_client_toolkit::reexports::calloop_wayland_source::WaylandSource;
use smithay_client_toolkit::registry::{ProvidesRegistryState, RegistryState};
use smithay_client_toolkit::seat::keyboard::{
    KeyEvent, KeyboardHandler, Keysym, Modifiers, RawModifiers,
};
use smithay_client_toolkit::seat::pointer::cursor_shape::CursorShapeManager;
use smithay_client_toolkit::seat::pointer::{
    BTN_LEFT, PointerEvent, PointerEventKind, PointerHandler,
};
use smithay_client_toolkit::seat::{Capability, SeatHandler, SeatState};
use smithay_client_toolkit::shell::WaylandSurface;
use smithay_client_toolkit::shell::wlr_layer::{
    Anchor, KeyboardInteractivity, Layer, LayerShell, LayerShellHandler, LayerSurface,
    LayerSurfaceConfigure,
};
use smithay_client_toolkit::shm::slot::SlotPool;
use smithay_client_toolkit::shm::{Shm, ShmHandler};
use smithay_client_toolkit::{delegate_dispatch2, delegate_registry, registry_handlers};
use wayland_client::globals::registry_queue_init;
use wayland_client::protocol::{
    wl_data_device, wl_data_device_manager::DndAction, wl_data_source, wl_keyboard, wl_output,
    wl_pointer, wl_seat, wl_shm, wl_surface,
};
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle};
use wayland_protocols::wp::cursor_shape::v1::client::wp_cursor_shape_device_v1::Shape as CursorShape;
use wayland_protocols::wp::fractional_scale::v1::client::{
    wp_fractional_scale_manager_v1::WpFractionalScaleManagerV1,
    wp_fractional_scale_v1::{self, WpFractionalScaleV1},
};
use wayland_protocols::wp::viewporter::client::{
    wp_viewport::WpViewport, wp_viewporter::WpViewporter,
};

use crate::error::WaylandError;
use crate::event::{CursorKind, KeyAction, KeyModifiers, PlatformEvent, translate_keysym};
use crate::port::{DisplayPort, FrameSlice, Waker};

#[cfg(test)]
mod tests;

/// Maximum bytes read from clipboard on Ctrl+V paste (guards against unbounded allocation).
const MAX_CLIPBOARD_BYTES: usize = 4096;

/// Convert `wp_fractional_scale_v1::preferred_scale` (`scale * 120`) to a floating scale.
pub(crate) fn fractional_scale(preferred: u32) -> f64 {
    f64::from(preferred.max(1)) / 120.0
}

struct AppState {
    registry_state: RegistryState,
    output_state: OutputState,
    shm: Shm,
    seat_state: SeatState,
    data_device_manager: Option<DataDeviceManagerState>,
    data_device: Option<DataDevice>,
    cursor_shape_manager: Option<CursorShapeManager>,
    keyboard: Option<wl_keyboard::WlKeyboard>,
    pointer: Option<wl_pointer::WlPointer>,
    loop_handle: smithay_client_toolkit::reexports::calloop::LoopHandle<'static, AppState>,
    layer: LayerSurface,
    viewport: Option<WpViewport>,
    fractional: Option<WpFractionalScaleV1>,
    logical_size: (u32, u32),
    scale: f64,
    has_fractional: bool,
    configured: bool,
    modifiers: KeyModifiers,
    pointer_serial: Option<u32>,
    current_cursor: CursorKind,
    events: VecDeque<PlatformEvent>,
}

/// Active Wayland layer-shell overlay implementing [`DisplayPort`].
pub struct LayerOverlay {
    conn: Connection,
    event_loop: EventLoop<'static, AppState>,
    state: AppState,
    pool: SlotPool,
    ping: Ping,
    closed: bool,
}

impl std::fmt::Debug for LayerOverlay {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LayerOverlay")
            .field("logical_size", &self.state.logical_size)
            .field("scale", &self.state.scale)
            .field("configured", &self.state.configured)
            .finish_non_exhaustive()
    }
}

impl LayerOverlay {
    /// Connect to `WAYLAND_DISPLAY` and create a full-screen `Layer::Overlay` surface with
    /// exclusive keyboard interactivity.
    ///
    /// # Errors
    ///
    /// Returns [`WaylandError`] if no Wayland compositor is reachable or required protocols
    /// (`wl_compositor`, `wl_shm`, `zwlr_layer_shell_v1`) are absent.
    pub fn open(namespace: &str) -> Result<Self, WaylandError> {
        let conn =
            Connection::connect_to_env().map_err(|e| WaylandError::Connect(e.to_string()))?;
        let (globals, event_queue) = registry_queue_init::<AppState>(&conn)
            .map_err(|e| WaylandError::Connect(e.to_string()))?;
        let qh = event_queue.handle();

        let compositor =
            CompositorState::bind(&globals, &qh).map_err(|e| WaylandError::MissingGlobal {
                global: "wl_compositor",
                detail: e.to_string(),
            })?;
        let shm = Shm::bind(&globals, &qh).map_err(|e| WaylandError::MissingGlobal {
            global: "wl_shm",
            detail: e.to_string(),
        })?;
        let layer_shell =
            LayerShell::bind(&globals, &qh).map_err(|e| WaylandError::MissingGlobal {
                global: "zwlr_layer_shell_v1",
                detail: e.to_string(),
            })?;

        let data_device_manager = DataDeviceManagerState::bind(&globals, &qh).ok();
        let cursor_shape_manager = CursorShapeManager::bind(&globals, &qh).ok();
        let viewporter = globals.bind::<WpViewporter, _, _>(&qh, 1..=1, ()).ok();
        let fractional_manager = globals
            .bind::<WpFractionalScaleManagerV1, _, _>(&qh, 1..=1, ())
            .ok();

        let wl_surface = compositor.create_surface(&qh);
        let layer = layer_shell.create_layer_surface(
            &qh,
            wl_surface,
            Layer::Overlay,
            Some(namespace),
            None,
        );
        layer.set_anchor(Anchor::all());
        layer.set_exclusive_zone(-1);
        layer.set_keyboard_interactivity(KeyboardInteractivity::Exclusive);

        let viewport = viewporter
            .as_ref()
            .map(|vp| vp.get_viewport(layer.wl_surface(), &qh, ()));
        let fractional = fractional_manager
            .as_ref()
            .map(|fm| fm.get_fractional_scale(layer.wl_surface(), &qh, ()));

        // Commit once without a buffer so the compositor sends the initial configure.
        layer.commit();

        let pool = SlotPool::new(4 * 1024 * 1024, &shm)
            .map_err(|e| WaylandError::Buffer(e.to_string()))?;

        let event_loop: EventLoop<'static, AppState> =
            EventLoop::try_new().map_err(|e| WaylandError::EventLoop(e.to_string()))?;
        let loop_handle = event_loop.handle();

        WaylandSource::new(conn.clone(), event_queue)
            .insert(loop_handle.clone())
            .map_err(|e| WaylandError::EventLoop(e.to_string()))?;

        let (ping, ping_source) =
            make_ping().map_err(|e| WaylandError::EventLoop(e.to_string()))?;
        loop_handle
            .insert_source(ping_source, |(), (), state: &mut AppState| {
                state.events.push_back(PlatformEvent::Wake);
            })
            .map_err(|e| WaylandError::EventLoop(e.to_string()))?;

        let state = AppState {
            registry_state: RegistryState::new(&globals),
            output_state: OutputState::new(&globals, &qh),
            shm,
            seat_state: SeatState::new(&globals, &qh),
            data_device_manager,
            data_device: None,
            cursor_shape_manager,
            keyboard: None,
            pointer: None,
            loop_handle,
            layer,
            viewport,
            fractional,
            logical_size: (0, 0),
            scale: 1.0,
            has_fractional: false,
            configured: false,
            modifiers: KeyModifiers::default(),
            pointer_serial: None,
            current_cursor: CursorKind::Default,
            events: VecDeque::new(),
        };

        Ok(Self {
            conn,
            event_loop,
            state,
            pool,
            ping,
            closed: false,
        })
    }

    fn teardown(&mut self) {
        if self.closed {
            return;
        }
        self.closed = true;
        if let Some(fractional) = self.state.fractional.take() {
            fractional.destroy();
        }
        if let Some(viewport) = self.state.viewport.take() {
            viewport.destroy();
        }
        if let Some(kb) = self.state.keyboard.take()
            && kb.version() >= 3
        {
            kb.release();
        }
        if let Some(ptr) = self.state.pointer.take()
            && ptr.version() >= 3
        {
            ptr.release();
        }
        // Detach buffer and commit empty surface before flushing so compositor releases grabs.
        let surface = self.state.layer.wl_surface();
        surface.attach(None, 0, 0);
        surface.commit();
        let _ = self.conn.flush();
    }
}

impl Drop for LayerOverlay {
    fn drop(&mut self) {
        self.teardown();
    }
}

impl DisplayPort for LayerOverlay {
    fn waker(&self) -> Waker {
        let ping = self.ping.clone();
        Waker::new(move || ping.ping())
    }

    fn next_event(&mut self) -> Result<PlatformEvent, WaylandError> {
        loop {
            if let Some(ev) = self.state.events.pop_front() {
                return Ok(ev);
            }
            self.event_loop
                .dispatch(None, &mut self.state)
                .map_err(|e| WaylandError::EventLoop(e.to_string()))?;
        }
    }

    fn present(&mut self, frame: FrameSlice<'_>) -> Result<(), WaylandError> {
        let width = i32::try_from(frame.width)
            .map_err(|_| WaylandError::Buffer("frame width exceeds i32".into()))?;
        let height = i32::try_from(frame.height)
            .map_err(|_| WaylandError::Buffer("frame height exceeds i32".into()))?;
        let stride = i32::try_from(frame.stride)
            .map_err(|_| WaylandError::Buffer("frame stride exceeds i32".into()))?;

        let (buffer, canvas) = self
            .pool
            .create_buffer(width, height, stride, wl_shm::Format::Argb8888)
            .map_err(|e| WaylandError::Buffer(e.to_string()))?;

        if canvas.len() < frame.data.len() {
            return Err(WaylandError::Buffer(format!(
                "SHM slot ({} bytes) smaller than frame ({} bytes)",
                canvas.len(),
                frame.data.len()
            )));
        }
        canvas[..frame.data.len()].copy_from_slice(frame.data);

        let wl_surface = self.state.layer.wl_surface();
        if let Some(ref viewport) = self.state.viewport
            && self.state.logical_size.0 > 0
            && self.state.logical_size.1 > 0
        {
            viewport.set_destination(
                self.state.logical_size.0 as i32,
                self.state.logical_size.1 as i32,
            );
        } else {
            wl_surface.set_buffer_scale((self.state.scale.round() as i32).max(1));
        }

        buffer
            .attach_to(wl_surface)
            .map_err(|e| WaylandError::Buffer(e.to_string()))?;
        wl_surface.damage_buffer(0, 0, width, height);
        wl_surface.commit();
        let _ = self.conn.flush();
        Ok(())
    }

    fn set_cursor(&mut self, cursor: CursorKind) {
        if self.state.current_cursor == cursor {
            return;
        }
        self.state.current_cursor = cursor;
        let (Some(manager), Some(pointer), Some(serial)) = (
            self.state.cursor_shape_manager.as_ref(),
            self.state.pointer.as_ref(),
            self.state.pointer_serial,
        ) else {
            return;
        };
        let shape = match cursor {
            CursorKind::Default => CursorShape::Default,
            CursorKind::Text => CursorShape::Text,
            CursorKind::Pointer => CursorShape::Pointer,
        };
        let qh = self.conn.new_event_queue::<AppState>().handle();
        let device = manager.get_shape_device(pointer, &qh);
        device.set_shape(serial, shape);
        device.destroy();
        let _ = self.conn.flush();
    }

    fn close(mut self) {
        self.teardown();
    }
}

impl AppState {
    fn emit_configure(&mut self) {
        if self.configured && self.logical_size.0 > 0 && self.logical_size.1 > 0 {
            self.events.push_back(PlatformEvent::Configure {
                width: self.logical_size.0,
                height: self.logical_size.1,
                scale: self.scale,
            });
        }
    }

    fn try_read_clipboard(&self) -> Option<String> {
        let device = self.data_device.as_ref()?;
        let offer = device.data().selection_offer()?;
        let mime = offer.with_mime_types(|mimes| {
            if mimes.iter().any(|m| m == "text/plain;charset=utf-8") {
                Some("text/plain;charset=utf-8".to_owned())
            } else if mimes.iter().any(|m| m == "text/plain") {
                Some("text/plain".to_owned())
            } else {
                None
            }
        })?;
        let mut pipe = offer.receive(mime).ok()?;
        let mut buf = Vec::with_capacity(256);
        let mut chunk = [0u8; 512];
        while buf.len() < MAX_CLIPBOARD_BYTES {
            let remaining = MAX_CLIPBOARD_BYTES - buf.len();
            let to_read = remaining.min(chunk.len());
            match pipe.read(&mut chunk[..to_read]) {
                Ok(0) => break,
                Ok(n) => buf.extend_from_slice(&chunk[..n]),
                Err(_) => break,
            }
        }
        String::from_utf8(buf).ok()
    }

    fn handle_key_event(&mut self, event: KeyEvent) {
        let Some(action) =
            translate_keysym(event.keysym, event.utf8.as_deref(), self.modifiers.ctrl)
        else {
            return;
        };
        if self.modifiers.ctrl && matches!(action, KeyAction::Char('v' | 'V')) {
            if let Some(text) = self.try_read_clipboard()
                && !text.is_empty()
            {
                self.events.push_back(PlatformEvent::Paste(text));
            }
            return;
        }
        self.events.push_back(PlatformEvent::Key {
            action,
            modifiers: self.modifiers,
        });
    }
}

impl CompositorHandler for AppState {
    fn scale_factor_changed(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_surface::WlSurface,
        new_factor: i32,
    ) {
        if !self.has_fractional {
            let scale = f64::from(new_factor.max(1));
            if (self.scale - scale).abs() > f64::EPSILON {
                self.scale = scale;
                self.emit_configure();
            }
        }
    }

    fn transform_changed(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_surface::WlSurface,
        _: wl_output::Transform,
    ) {
    }

    fn frame(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: u32) {}

    fn surface_enter(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_surface::WlSurface,
        _: &wl_output::WlOutput,
    ) {
    }

    fn surface_leave(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_surface::WlSurface,
        _: &wl_output::WlOutput,
    ) {
    }
}

impl OutputHandler for AppState {
    fn output_state(&mut self) -> &mut OutputState {
        &mut self.output_state
    }

    fn new_output(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_output::WlOutput) {}

    fn update_output(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_output::WlOutput) {}

    fn output_destroyed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_output::WlOutput) {}
}

impl LayerShellHandler for AppState {
    fn closed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &LayerSurface) {
        self.events.push_back(PlatformEvent::Closed);
    }

    fn configure(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &LayerSurface,
        configure: LayerSurfaceConfigure,
        _: u32,
    ) {
        let (w, h) = configure.new_size;
        if w > 0 && h > 0 {
            self.logical_size = (w, h);
        }
        self.configured = true;
        self.emit_configure();
    }
}

impl SeatHandler for AppState {
    fn seat_state(&mut self) -> &mut SeatState {
        &mut self.seat_state
    }

    fn new_seat(&mut self, _: &Connection, qh: &QueueHandle<Self>, seat: wl_seat::WlSeat) {
        if self.data_device.is_none()
            && let Some(ref mgr) = self.data_device_manager
        {
            self.data_device = Some(mgr.get_data_device(qh, &seat));
        }
    }

    fn new_capability(
        &mut self,
        _: &Connection,
        qh: &QueueHandle<Self>,
        seat: wl_seat::WlSeat,
        capability: Capability,
    ) {
        match capability {
            Capability::Keyboard if self.keyboard.is_none() => {
                match self.seat_state.get_keyboard_with_repeat(
                    qh,
                    &seat,
                    None,
                    self.loop_handle.clone(),
                    Box::new(|state, _, event| {
                        state.handle_key_event(event);
                    }),
                ) {
                    Ok(kb) => self.keyboard = Some(kb),
                    Err(err) => tracing::warn!(error = %err, "failed to bind Wayland keyboard"),
                }
            }
            Capability::Pointer if self.pointer.is_none() => {
                match self.seat_state.get_pointer(qh, &seat) {
                    Ok(ptr) => self.pointer = Some(ptr),
                    Err(err) => tracing::warn!(error = %err, "failed to bind Wayland pointer"),
                }
            }
            _ => {}
        }
    }

    fn remove_capability(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: wl_seat::WlSeat,
        capability: Capability,
    ) {
        match capability {
            Capability::Keyboard => {
                if let Some(kb) = self.keyboard.take()
                    && kb.version() >= 3
                {
                    kb.release();
                }
            }
            Capability::Pointer => {
                if let Some(ptr) = self.pointer.take()
                    && ptr.version() >= 3
                {
                    ptr.release();
                }
            }
            _ => {}
        }
    }

    fn remove_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_seat::WlSeat) {}
}

impl KeyboardHandler for AppState {
    fn enter(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_keyboard::WlKeyboard,
        _: &wl_surface::WlSurface,
        _: u32,
        _: &[u32],
        _: &[Keysym],
    ) {
    }

    fn leave(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_keyboard::WlKeyboard,
        _: &wl_surface::WlSurface,
        _: u32,
    ) {
    }

    fn press_key(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_keyboard::WlKeyboard,
        _: u32,
        event: KeyEvent,
    ) {
        self.handle_key_event(event);
    }

    fn repeat_key(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_keyboard::WlKeyboard,
        _: u32,
        event: KeyEvent,
    ) {
        self.handle_key_event(event);
    }

    fn release_key(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_keyboard::WlKeyboard,
        _: u32,
        _: KeyEvent,
    ) {
    }

    fn update_modifiers(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_keyboard::WlKeyboard,
        _: u32,
        modifiers: Modifiers,
        _: RawModifiers,
        _: u32,
    ) {
        self.modifiers = KeyModifiers {
            ctrl: modifiers.ctrl,
            shift: modifiers.shift,
            alt: modifiers.alt,
        };
    }
}

impl PointerHandler for AppState {
    fn pointer_frame(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_pointer::WlPointer,
        events: &[PointerEvent],
    ) {
        for ev in events {
            let (x, y) = ev.position;
            match ev.kind {
                PointerEventKind::Enter { serial } => {
                    self.pointer_serial = Some(serial);
                    self.events.push_back(PlatformEvent::PointerMove { x, y });
                }
                PointerEventKind::Motion { .. } => {
                    self.events.push_back(PlatformEvent::PointerMove { x, y });
                }
                PointerEventKind::Press { button, serial, .. } => {
                    self.pointer_serial = Some(serial);
                    self.events.push_back(PlatformEvent::PointerButton {
                        pressed: true,
                        left: button == BTN_LEFT,
                    });
                }
                PointerEventKind::Release { button, serial, .. } => {
                    self.pointer_serial = Some(serial);
                    self.events.push_back(PlatformEvent::PointerButton {
                        pressed: false,
                        left: button == BTN_LEFT,
                    });
                }
                PointerEventKind::Leave { .. } | PointerEventKind::Axis { .. } => {}
            }
        }
    }
}

impl ShmHandler for AppState {
    fn shm_state(&mut self) -> &mut Shm {
        &mut self.shm
    }
}

impl DataDeviceHandler for AppState {
    fn enter(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_data_device::WlDataDevice,
        _: f64,
        _: f64,
        _: &wl_surface::WlSurface,
    ) {
    }
    fn leave(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_data_device::WlDataDevice) {}
    fn motion(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_data_device::WlDataDevice,
        _: f64,
        _: f64,
    ) {
    }
    fn selection(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_data_device::WlDataDevice,
    ) {
    }
    fn drop_performed(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_data_device::WlDataDevice,
    ) {
    }
}

impl DataOfferHandler for AppState {
    fn source_actions(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &mut DragOffer,
        _: DndAction,
    ) {
    }
    fn selected_action(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &mut DragOffer,
        _: DndAction,
    ) {
    }
}

impl DataSourceHandler for AppState {
    fn accept_mime(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_data_source::WlDataSource,
        _: Option<String>,
    ) {
    }
    fn send_request(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_data_source::WlDataSource,
        _: String,
        _: WritePipe,
    ) {
    }
    fn cancelled(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_data_source::WlDataSource,
    ) {
    }
    fn dnd_dropped(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_data_source::WlDataSource,
    ) {
    }
    fn dnd_finished(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_data_source::WlDataSource,
    ) {
    }
    fn action(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_data_source::WlDataSource,
        _: DndAction,
    ) {
    }
}

impl ProvidesRegistryState for AppState {
    fn registry(&mut self) -> &mut RegistryState {
        &mut self.registry_state
    }
    registry_handlers![OutputState, SeatState];
}

impl Dispatch<WpViewporter, ()> for AppState {
    fn event(
        _: &mut Self,
        _: &WpViewporter,
        _: wayland_protocols::wp::viewporter::client::wp_viewporter::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<WpViewport, ()> for AppState {
    fn event(
        _: &mut Self,
        _: &WpViewport,
        _: wayland_protocols::wp::viewporter::client::wp_viewport::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<WpFractionalScaleManagerV1, ()> for AppState {
    fn event(
        _: &mut Self,
        _: &WpFractionalScaleManagerV1,
        _: wayland_protocols::wp::fractional_scale::v1::client::wp_fractional_scale_manager_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<WpFractionalScaleV1, ()> for AppState {
    fn event(
        state: &mut Self,
        _: &WpFractionalScaleV1,
        event: wp_fractional_scale_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let wp_fractional_scale_v1::Event::PreferredScale { scale } = event {
            state.has_fractional = true;
            let new_scale = fractional_scale(scale);
            if (state.scale - new_scale).abs() > f64::EPSILON {
                state.scale = new_scale;
                state.emit_configure();
            }
        }
    }
}

delegate_registry!(AppState);
delegate_dispatch2!(AppState);
