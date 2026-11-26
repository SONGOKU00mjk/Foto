// SPDX-License-Identifier: GPL-3.0-only
//! Native wallpaper daemon: one background layer surface per output.
//!
//! Run as "foto wall-daemon". It listens on $XDG_RUNTIME_DIR/foto-wall.sock and
//! accepts JSON lines like {"action":"set","path":"...","mode":"fill"}.
//! The launcher uses it through the "native" wallpaper backend.

use std::io::{BufRead, BufReader};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;

use calloop::channel::Event as ChannelEvent;
use calloop::{EventLoop, LoopHandle, LoopSignal};
use image::{Rgba, RgbaImage};
use serde::Deserialize;
use smithay_client_toolkit::compositor::{CompositorHandler, CompositorState};
use smithay_client_toolkit::delegate_registry;
use smithay_client_toolkit::output::{OutputHandler, OutputState};
use smithay_client_toolkit::registry::{ProvidesRegistryState, RegistryState};
use smithay_client_toolkit::registry_handlers;
use smithay_client_toolkit::shell::WaylandSurface;
use smithay_client_toolkit::shell::wlr_layer::{
    Anchor, KeyboardInteractivity, Layer, LayerShell, LayerShellHandler, LayerSurface,
    LayerSurfaceConfigure,
};
use smithay_client_toolkit::shm::slot::SlotPool;
use smithay_client_toolkit::shm::{Shm, ShmHandler};
use tiny_skia::Pixmap;
use wayland_client::globals::registry_queue_init;
use wayland_client::protocol::{wl_output, wl_shm, wl_surface};
use wayland_client::{Connection, QueueHandle};

use crate::config::FillMode;

#[derive(Deserialize, Debug)]
struct Command {
    action: String,
    #[serde(default)]
    path: Option<PathBuf>,
    #[serde(default)]
    mode: Option<String>,
    #[serde(default)]
    output: Option<String>,
}

pub fn socket_path() -> PathBuf {
    if let Some(explicit) = std::env::var_os("FOTO_WALL_SOCKET") {
        return PathBuf::from(explicit);
    }
    if let Some(runtime) = std::env::var_os("XDG_RUNTIME_DIR") {
        return PathBuf::from(runtime).join("foto-wall.sock");
    }
    PathBuf::from(format!("/tmp/foto-wall-{}.sock", unsafe { libc::getuid() }))
}

struct OutputSurface {
    output: wl_output::WlOutput,
    layer: LayerSurface,
    width: u32,
    height: u32,
    scale: i32,
    pixmap: Option<Pixmap>,
}

struct Wall {
    qh: QueueHandle<Wall>,
    signal: LoopSignal,
    registry: RegistryState,
    compositor: CompositorState,
    layer_shell: LayerShell,
    shm: Shm,
    pool: SlotPool,
    outputs: OutputState,
    surfaces: Vec<OutputSurface>,
    image: Option<RgbaImage>,
    mode: FillMode,
    target: Option<String>,
}

pub fn run() -> anyhow::Result<()> {
    let socket = socket_path();
    if UnixStream::connect(&socket).is_ok() {
        return Ok(());
    }
    let _ = std::fs::remove_file(&socket);

    let connection = Connection::connect_to_env()
        .map_err(|err| anyhow::anyhow!("foto wall-daemon: no Wayland connection: {err}"))?;
    let (globals, queue) = registry_queue_init(&connection)?;
    let qh = queue.handle();
    let compositor = CompositorState::bind(&globals, &qh)
        .map_err(|err| anyhow::anyhow!("foto wall-daemon: wl_compositor: {err}"))?;
    let layer_shell = LayerShell::bind(&globals, &qh)
        .map_err(|err| anyhow::anyhow!("foto wall-daemon: wlr-layer-shell: {err}"))?;
    let shm = Shm::bind(&globals, &qh)
        .map_err(|err| anyhow::anyhow!("foto wall-daemon: wl_shm: {err}"))?;
    let outputs = OutputState::new(&globals, &qh);
    let registry = RegistryState::new(&globals);

    let mut event_loop: EventLoop<Wall> = EventLoop::try_new()?;
    let loop_handle: LoopHandle<'static, Wall> = event_loop.handle();
    let signal = event_loop.get_signal();
    let (command_tx, command_channel) = calloop::channel::channel::<Command>();

    let listener = UnixListener::bind(&socket).map_err(|err| {
        anyhow::anyhow!("foto wall-daemon: cannot bind {}: {err}", socket.display())
    })?;
    let _ = std::fs::set_permissions(&socket, std::fs::Permissions::from_mode(0o600));
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let reader = BufReader::new(stream);
            for line in reader.lines().map_while(Result::ok) {
                if let Ok(command) = serde_json::from_str::<Command>(line.trim())
                    && command_tx.send(command).is_err()
                {
                    return;
                }
            }
        }
    });

    let pool = SlotPool::new(1920 * 1080 * 4, &shm)
        .map_err(|err| anyhow::anyhow!("foto wall-daemon: shm pool: {err}"))?;
    let restored = crate::state::WallpaperState::load();
    let restored_image = if restored.backend.as_deref() == Some("native") {
        restored
            .path
            .and_then(|path| image::open(path).ok())
            .map(|image| image.into_rgba8())
    } else {
        None
    };
    let mut wall = Wall {
        qh: qh.clone(),
        signal,
        registry,
        compositor,
        layer_shell,
        shm,
        pool,
        outputs,
        surfaces: Vec::new(),
        image: restored_image,
        mode: FillMode::Fill,
        target: None,
    };

    loop_handle
        .insert_source(command_channel, |event, _, wall: &mut Wall| {
            if let ChannelEvent::Msg(command) = event {
                wall.handle(command);
            }
        })
        .map_err(|err| anyhow::anyhow!("foto wall-daemon: command channel: {err}"))?;
    smithay_client_toolkit::reexports::calloop_wayland_source::WaylandSource::new(
        connection, queue,
    )
    .insert(loop_handle)
    .map_err(|err| anyhow::anyhow!("foto wall-daemon: wayland source: {err}"))?;

    event_loop.run(None, &mut wall, |_| {})?;
    let _ = std::fs::remove_file(&socket);
    Ok(())
}

impl Wall {
    fn handle(&mut self, command: Command) {
        match command.action.as_str() {
            "set" => {
                let Some(path) = command.path else {
                    return;
                };
                self.mode = match command.mode.as_deref() {
                    Some("fit") => FillMode::Fit,
                    Some("stretch") => FillMode::Stretch,
                    Some("center") => FillMode::Center,
                    Some("tile") => FillMode::Tile,
                    _ => FillMode::Fill,
                };
                self.target = command.output.clone();
                let Ok(image) = image::open(&path) else {
                    eprintln!("foto wall-daemon: cannot open {}", path.display());
                    return;
                };
                self.image = Some(image.into_rgba8());
                self.rerender();
                crate::state::WallpaperState::default().record(
                    &path,
                    "native",
                    command.output.as_deref(),
                );
            }
            "stop" => self.signal.stop(),
            _ => {}
        }
    }

    fn rerender(&mut self) {
        for index in 0..self.surfaces.len() {
            if let Some(target) = &self.target
                && self.output_name(index).as_deref() != Some(target.as_str())
            {
                continue;
            }
            self.render(index);
            self.draw(index);
        }
    }

    fn output_name(&self, index: usize) -> Option<String> {
        self.outputs
            .info(&self.surfaces[index].output)
            .and_then(|info| info.name)
    }

    fn render(&mut self, index: usize) {
        let Some(image) = &self.image else {
            return;
        };
        if let Some(target) = &self.target
            && self.output_name(index).as_deref() != Some(target.as_str())
        {
            return;
        }
        let surface = &mut self.surfaces[index];
        surface.pixmap = render_for_output(
            image,
            surface.width,
            surface.height,
            surface.scale,
            self.mode,
        );
    }

    fn draw(&mut self, index: usize) {
        let Some(surface) = self.surfaces.get(index) else {
            return;
        };
        if surface.width == 0 || surface.height == 0 {
            return;
        }
        let scale = surface.scale.max(1) as u32;
        let width = surface.width * scale;
        let height = surface.height * scale;
        let (buffer, canvas) = match self.pool.create_buffer(
            width as i32,
            height as i32,
            (width * 4) as i32,
            wl_shm::Format::Argb8888,
        ) {
            Ok(values) => values,
            Err(_) => return,
        };
        if let Some(pixmap) = &surface.pixmap {
            let source = pixmap.data();
            let length = canvas.len().min(source.len());
            for offset in (0..length).step_by(4) {
                canvas[offset] = source[offset + 2];
                canvas[offset + 1] = source[offset + 1];
                canvas[offset + 2] = source[offset];
                canvas[offset + 3] = source[offset + 3];
            }
        } else {
            for pixel in canvas.as_chunks_mut::<4>().0 {
                pixel[0] = 12;
                pixel[1] = 12;
                pixel[2] = 16;
                pixel[3] = 255;
            }
        }
        let wl_surface = surface.layer.wl_surface();
        wl_surface.set_buffer_scale(scale as i32);
        wl_surface.damage_buffer(0, 0, width as i32, height as i32);
        if buffer.attach_to(wl_surface).is_ok() {
            surface.layer.commit();
        }
    }

    fn add_output(&mut self, output: wl_output::WlOutput) {
        if self.surfaces.iter().any(|surface| surface.output == output) {
            return;
        }
        let surface = self.compositor.create_surface(&self.qh);
        let layer = self.layer_shell.create_layer_surface(
            &self.qh,
            surface,
            Layer::Background,
            Some("foto-wall"),
            Some(&output),
        );
        layer.set_anchor(Anchor::TOP | Anchor::BOTTOM | Anchor::LEFT | Anchor::RIGHT);
        layer.set_exclusive_zone(-1);
        layer.set_keyboard_interactivity(KeyboardInteractivity::None);
        layer.set_size(0, 0);
        layer.commit();
        self.surfaces.push(OutputSurface {
            output,
            layer,
            width: 0,
            height: 0,
            scale: 1,
            pixmap: None,
        });
    }
}

fn render_for_output(
    image: &RgbaImage,
    width: u32,
    height: u32,
    scale: i32,
    mode: FillMode,
) -> Option<Pixmap> {
    let scale = scale.max(1) as u32;
    let width = width.max(1) * scale;
    let height = height.max(1) * scale;
    let mut output = RgbaImage::from_pixel(width, height, Rgba([12, 12, 16, 255]));
    match mode {
        FillMode::Fill => {
            let (iw, ih) = image.dimensions();
            let factor = (width as f32 / iw as f32).max(height as f32 / ih as f32);
            let target_w = (iw as f32 * factor).ceil().max(1.0) as u32;
            let target_h = (ih as f32 * factor).ceil().max(1.0) as u32;
            let resized = image::imageops::resize(
                image,
                target_w,
                target_h,
                image::imageops::FilterType::Triangle,
            );
            let x = target_w.saturating_sub(width) / 2;
            let y = target_h.saturating_sub(height) / 2;
            let crop = image::imageops::crop_imm(
                &resized,
                x,
                y,
                width.min(target_w),
                height.min(target_h),
            )
            .to_image();
            blit(&mut output, &crop, 0, 0);
        }
        FillMode::Stretch => {
            output = image::imageops::resize(
                image,
                width,
                height,
                image::imageops::FilterType::Triangle,
            );
        }
        FillMode::Fit => {
            let (iw, ih) = image.dimensions();
            let factor = (width as f32 / iw as f32).min(height as f32 / ih as f32);
            let target_w = (iw as f32 * factor).ceil().max(1.0) as u32;
            let target_h = (ih as f32 * factor).ceil().max(1.0) as u32;
            let resized = image::imageops::resize(
                image,
                target_w,
                target_h,
                image::imageops::FilterType::Triangle,
            );
            blit(
                &mut output,
                &resized,
                (width.saturating_sub(target_w)) / 2,
                (height.saturating_sub(target_h)) / 2,
            );
        }
        FillMode::Center => {
            let (iw, ih) = image.dimensions();
            blit(
                &mut output,
                image,
                (width.saturating_sub(iw)) / 2,
                (height.saturating_sub(ih)) / 2,
            );
        }
        FillMode::Tile => {
            let (iw, ih) = image.dimensions();
            let mut y = 0;
            while y < height {
                let mut x = 0;
                while x < width {
                    blit(&mut output, image, x, y);
                    x += iw.max(1);
                }
                y += ih.max(1);
            }
        }
    }
    crate::wallpaper::thumbs::rgba_to_pixmap(output.width(), output.height(), output.as_raw())
}

fn blit(target: &mut RgbaImage, source: &RgbaImage, offset_x: u32, offset_y: u32) {
    let (tw, th) = target.dimensions();
    let (sw, sh) = source.dimensions();
    for y in 0..sh {
        let ty = offset_y + y;
        if ty >= th {
            break;
        }
        for x in 0..sw {
            let tx = offset_x + x;
            if tx >= tw {
                break;
            }
            let pixel = *source.get_pixel(x, y);
            if pixel[3] != 0 {
                target.put_pixel(tx, ty, pixel);
            }
        }
    }
}

impl CompositorHandler for Wall {
    fn scale_factor_changed(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_surface::WlSurface,
        _: i32,
    ) {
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

impl OutputHandler for Wall {
    fn output_state(&mut self) -> &mut OutputState {
        &mut self.outputs
    }

    fn new_output(&mut self, _: &Connection, _: &QueueHandle<Self>, output: wl_output::WlOutput) {
        self.add_output(output);
    }

    fn update_output(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        output: wl_output::WlOutput,
    ) {
        if let Some(index) = self
            .surfaces
            .iter()
            .position(|surface| surface.output == output)
        {
            let scale = self
                .outputs
                .info(&output)
                .map(|info| info.scale_factor.max(1))
                .unwrap_or(1);
            if self.surfaces[index].scale != scale {
                self.surfaces[index].scale = scale;
                self.render(index);
                self.draw(index);
            }
        }
    }

    fn output_destroyed(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        output: wl_output::WlOutput,
    ) {
        self.surfaces.retain(|surface| surface.output != output);
    }
}

impl LayerShellHandler for Wall {
    fn closed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &LayerSurface) {}

    fn configure(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        layer: &LayerSurface,
        configure: LayerSurfaceConfigure,
        _: u32,
    ) {
        let Some(index) = self
            .surfaces
            .iter()
            .position(|surface| surface.layer.wl_surface() == layer.wl_surface())
        else {
            return;
        };
        let scale = self
            .outputs
            .info(&self.surfaces[index].output)
            .map(|info| info.scale_factor.max(1))
            .unwrap_or(1);
        let surface = &mut self.surfaces[index];
        surface.scale = scale;
        surface.width = configure.new_size.0.max(1);
        surface.height = configure.new_size.1.max(1);
        self.render(index);
        self.draw(index);
    }
}

impl ShmHandler for Wall {
    fn shm_state(&mut self) -> &mut Shm {
        &mut self.shm
    }
}

impl ProvidesRegistryState for Wall {
    fn registry(&mut self) -> &mut RegistryState {
        &mut self.registry
    }

    registry_handlers![OutputState];
}

delegate_registry!(Wall);
smithay_client_toolkit::delegate_dispatch2!(Wall);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_fill_and_tile_to_the_output_size() {
        let image = RgbaImage::from_pixel(4, 2, Rgba([10, 20, 30, 255]));
        let full = render_for_output(&image, 64, 48, 1, FillMode::Fill).unwrap();
        assert_eq!((full.width(), full.height()), (64, 48));
        let tiled = render_for_output(&image, 64, 48, 1, FillMode::Tile).unwrap();
        assert_eq!((tiled.width(), tiled.height()), (64, 48));
    }

    #[test]
    fn renders_fit_without_exceeding_the_output() {
        let image = RgbaImage::from_pixel(100, 10, Rgba([1, 2, 3, 255]));
        let fitted = render_for_output(&image, 64, 64, 1, FillMode::Fit).unwrap();
        assert_eq!((fitted.width(), fitted.height()), (64, 64));
    }
}
