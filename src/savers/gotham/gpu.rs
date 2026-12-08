//! Gotham Skyline on the graphics card.
//!
//! The rest of this project draws every frame on the processor into a
//! plain array of pixels, and that is how this saver began too. But at one
//! cell to a screen pixel a wide monitor has seven million cells, and
//! three of the per-frame jobs touch most of them: the drifting sky, the
//! water, and the smoke. On the processor those cost about 25 milliseconds
//! of a 33 millisecond frame. A graphics card does the same work in well
//! under one.
//!
//! So the work is SPLIT, each half going to what suits it:
//!
//!   PROCESSOR (the Rust in gotham.rs)       GRAPHICS CARD (shaders.hlsl)
//!   - designing the city                    - the sky, clouds drifting
//!   - painting each building, once,         - the water's reflection
//!     into the lasting picture              - the chimney smoke
//!   - finding what each water cell mirrors  - laying the layers over
//!   - the small moving things, drawn into   - the fade in and out
//!     two see-through LAYERS: flashers,     - putting it on the screen
//!     clock hands, wheel; and the airships
//!
//! This file is the join. Each frame it sends the graphics card whatever
//! has changed (a newly built tower's columns of the picture; the few
//! tiles of the layers that were drawn on), a handful of numbers (the
//! time, where the clouds have got to), and asks for the two passes the
//! shaders describe.
//!
//! IF ANYTHING HERE FAILS (no Direct3D 11, a driver error, a lost device)
//! the caller falls back to the processor path, which is complete on its
//! own. That is also why the tests and the offscreen pictures still use
//! the processor path: it is the reference, and `examples/gpu_check.rs`
//! compares this one against it.
//!
//! The Direct3D calls are `unsafe` because they are calls into Windows
//! through raw interfaces. What keeps them sound here is ordinary care
//! with sizes: every buffer handed over is at least as large as the
//! rectangle and row length that go with it, and those are computed in
//! one place for each upload.

use std::ffi::c_void;

use windows::core::PCSTR;
use windows::Win32::Foundation::{HMODULE, HWND};
use windows::Win32::Graphics::Direct3D::Fxc::D3DCompile;
use windows::Win32::Graphics::Direct3D::{
    ID3DBlob, D3D_DRIVER_TYPE_HARDWARE, D3D_FEATURE_LEVEL_11_0, D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST,
};
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;

use super::{
    cfg, Paint, Rgb, Scene, FAR_AWAY, FOG_BANK, FOG_COLOUR, FOG_PER_UNIT, FOG_SEED, FOG_TH, FOG_THICK, FOG_TOP, FOG_TW, FOG_WIND,
    FOG_Z, MIST_DEPTH, MIST_FAR, MIST_HIGH, MIST_NEAR, MIST_THICK, SKY_CLOUD, SKY_DARK, SKY_RED, SMOKE, SMOKE_IN_FRONT, SMOKE_THIN,
};

const SHADERS: &str = include_str!("shaders.hlsl");

/// The most plumes the shader has room for.
const MAX_PLUMES: usize = 4;

/// Turn any Windows error into a line of text saying what was being done.
fn failed<T>(doing: &str, result: windows::core::Result<T>) -> Result<T, String> {
    result.map_err(|error| format!("{doing}: {error}"))
}

// ---------------------------------------------------------------------------
// A see-through layer
// ---------------------------------------------------------------------------

/// The side of one square tile of a layer, in cells.
const TILE: usize = 64;

/// A see-through picture the size of the scene, for the small moving
/// things. Almost all of it is empty almost all of the time, so it is
/// divided into tiles and only the tiles that were drawn on (or were
/// drawn on last frame, and so must now be wiped) are sent to the
/// graphics card.
///
/// A cell holds a colour and how solid it is, with the colour already
/// multiplied by the solidity: "premultiplied alpha". Laying such a layer
/// over a picture is then `layer + picture * (1 - solid)` for every cell,
/// drawn on or not. A searchlight beam is colour with no solidity: it
/// adds its light and hides nothing.
pub(super) struct Layer {
    w: usize,
    h: usize,
    /// 0xAARRGGBB, which in memory is the bytes blue, green, red, alpha:
    /// the order Direct3D's B8G8R8A8 format wants.
    pixels: Vec<u32>,
    tiles_w: usize,
    /// Tiles drawn on this frame.
    dirty: Vec<bool>,
    /// Tiles wiped at the start of this frame: the graphics card still
    /// holds what was on them.
    wiped: Vec<bool>,
}

impl Layer {
    fn new(w: usize, h: usize) -> Layer {
        let (tiles_w, tiles_h) = (w.div_ceil(TILE), h.div_ceil(TILE));
        Layer {
            w,
            h,
            pixels: vec![0; w * h],
            tiles_w,
            dirty: vec![false; tiles_w * tiles_h],
            wiped: vec![false; tiles_w * tiles_h],
        }
    }

    /// The cells of a tile: left, top, right (one past), bottom (one past).
    fn bounds(&self, tile: usize) -> (usize, usize, usize, usize) {
        let (tx, ty) = (tile % self.tiles_w, tile / self.tiles_w);
        (tx * TILE, ty * TILE, ((tx + 1) * TILE).min(self.w), ((ty + 1) * TILE).min(self.h))
    }

    /// Wipe everything drawn last frame, ready for this one.
    fn begin(&mut self) {
        for tile in 0..self.dirty.len() {
            if !self.dirty[tile] {
                continue;
            }
            let (left, top, right, bottom) = self.bounds(tile);
            for y in top..bottom {
                self.pixels[y * self.w + left..y * self.w + right].fill(0);
            }
            self.dirty[tile] = false;
            self.wiped[tile] = true;
        }
    }

    fn touch(&mut self, i: usize) {
        self.dirty[(i / self.w / TILE) * self.tiles_w + (i % self.w) / TILE] = true;
    }
}

impl Paint for Layer {
    fn blend(&mut self, i: usize, colour: Rgb, cover: f32) {
        let cover = cover.clamp(0.0, 1.0);
        let under = self.pixels[i];
        // "Over": the new colour, as solid as it is, on top of whatever
        // this layer already holds here.
        let channel = |shift: u32, value: f32| {
            let below = ((under >> shift) & 0xFF) as f32;
            ((value.clamp(0.0, 255.0) * cover + below * (1.0 - cover)).round() as u32).min(255) << shift
        };
        self.pixels[i] = channel(24, 255.0) | channel(16, colour[0]) | channel(8, colour[1]) | channel(0, colour[2]);
        self.touch(i);
    }

    fn light(&mut self, i: usize, light: Rgb) {
        let under = self.pixels[i];
        let channel = |shift: u32, value: f32| {
            ((((under >> shift) & 0xFF) as f32 + value.max(0.0)).round() as u32).min(255) << shift
        };
        self.pixels[i] = (under & 0xFF00_0000) | channel(16, light[0]) | channel(8, light[1]) | channel(0, light[2]);
        self.touch(i);
    }
}

// ---------------------------------------------------------------------------
// The numbers sent with every frame
// ---------------------------------------------------------------------------

/// Must match `cbuffer Frame` in shaders.hlsl field for field: the
/// graphics card reads this very block of memory.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Frame {
    size: [f32; 4],
    clock: [f32; 4],
    misc: [f32; 4],
    seeds: [u32; 4],
    plume_seed: [u32; 4],
    sky_dark: [f32; 4],
    sky_red: [f32; 4],
    sky_cloud: [f32; 4],
    smoke: [f32; 4],
    smoke_thin: [f32; 4],
    plume_a: [[f32; 4]; MAX_PLUMES],
    plume_b: [[f32; 4]; MAX_PLUMES],
    /// The harbour fog (`Scene::draw_fog`): its ground row on screen,
    /// cells per world unit at its distance, the wind's clock, and 1 if
    /// it is on; then its fixed sizes; then its colour.
    fog_a: [f32; 4],
    fog_b: [f32; 4],
    fog_c: [f32; 4],
    fog_colour: [f32; 4],
    /// The mist on the water (`Scene::mist_over`): how near it begins, how
    /// far it reaches, how high it lies, the camera's height; then the
    /// lens length, the picture's middle column, how thick it gets, and
    /// how much of it makes it that thick.
    mist_a: [f32; 4],
    mist_b: [f32; 4],
}

fn colour(c: Rgb) -> [f32; 4] {
    [c[0], c[1], c[2], 0.0]
}

// ---------------------------------------------------------------------------
// The renderer
// ---------------------------------------------------------------------------

/// A picture on the graphics card, and the handle shaders read it by.
struct Texture {
    texture: ID3D11Texture2D,
    view: ID3D11ShaderResourceView,
}

pub struct Gpu {
    device: ID3D11Device,
    context: ID3D11DeviceContext,
    /// The window's chain of screen pictures, or `None` when drawing to a
    /// hidden picture for checking.
    swap: Option<IDXGISwapChain1>,
    /// What pass 2 draws into: the screen, or the hidden picture.
    target: ID3D11RenderTargetView,
    target_texture: ID3D11Texture2D,
    /// Its size in screen pixels, and how many of them make one cell.
    target_size: (u32, u32),
    pixel: i32,
    /// The scene's size in cells.
    w: usize,
    h: usize,

    vertex: ID3D11VertexShader,
    scene_shader: ID3D11PixelShader,
    final_shader: ID3D11PixelShader,
    frame: ID3D11Buffer,
    /// Lets a shader read a blend of neighbouring cells (see "SMOOTHING
    /// THE EDGES" in shaders.hlsl).
    sampler: ID3D11SamplerState,
    /// Whether to smooth the edges. On for a window unless the setting
    /// says otherwise; the comparison against the processor's picture
    /// turns it off, since the processor does no smoothing.
    pub smooth: bool,

    canvas: Texture,
    mirror: Texture,
    layers: [Texture; 2],
    /// The hidden picture pass 1 draws and pass 2 reads.
    scene: Texture,
    scene_target: ID3D11RenderTargetView,
    /// Sky glow and the two cloud strips: made anew for each city.
    sky: Option<[Texture; 4]>,
    /// The city those were made for (see `Scene::generation`).
    generation: u32,

    layer_a: Layer,
    layer_b: Layer,
}

impl Gpu {
    /// Set up to draw a scene of `w` x `h` cells into a window, each cell
    /// `pixel` screen pixels across.
    pub fn for_window(window: isize, w: i32, h: i32, pixel: i32) -> Result<Gpu, String> {
        unsafe {
            let (device, context) = Self::device()?;
            let factory: IDXGIFactory2 = failed("finding the display system", CreateDXGIFactory1())?;
            let description = DXGI_SWAP_CHAIN_DESC1 {
                // Zero means "the size of the window".
                Width: 0,
                Height: 0,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                BufferCount: 2,
                Scaling: DXGI_SCALING_STRETCH,
                SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
                AlphaMode: DXGI_ALPHA_MODE_IGNORE,
                ..Default::default()
            };
            let swap = failed(
                "making the window's screen pictures",
                factory.CreateSwapChainForHwnd(&device, HWND(window as *mut c_void), &description, None, None),
            )?;
            let back: ID3D11Texture2D = failed("reaching the screen picture", swap.GetBuffer(0))?;
            let mut size = D3D11_TEXTURE2D_DESC::default();
            back.GetDesc(&mut size);
            Self::finish(device, context, Some(swap), back, (size.Width, size.Height), w, h, pixel)
        }
    }

    /// Set up to draw into a hidden picture instead of a window, one
    /// screen pixel to a cell, so the result can be read back and compared.
    pub fn offscreen(w: i32, h: i32) -> Result<Gpu, String> {
        unsafe {
            let (device, context) = Self::device()?;
            let target = Self::blank(&device, w as u32, h as u32, DXGI_FORMAT_B8G8R8A8_UNORM, true)?;
            Self::finish(device, context, None, target, (w as u32, h as u32), w, h, 1)
        }
    }

    unsafe fn device() -> Result<(ID3D11Device, ID3D11DeviceContext), String> {
        let (mut device, mut context) = (None, None);
        failed(
            "starting Direct3D 11",
            D3D11CreateDevice(
                None,
                D3D_DRIVER_TYPE_HARDWARE,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                Some(&[D3D_FEATURE_LEVEL_11_0]),
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                Some(&mut context),
            ),
        )?;
        Ok((device.ok_or("Direct3D gave no device")?, context.ok_or("Direct3D gave no context")?))
    }

    /// An empty picture on the graphics card, for shaders to read and,
    /// if `drawable`, to draw into.
    unsafe fn blank(
        device: &ID3D11Device,
        w: u32,
        h: u32,
        format: DXGI_FORMAT,
        drawable: bool,
    ) -> Result<ID3D11Texture2D, String> {
        // Direct3D 11 promises pictures up to 16384 a side and no more.
        if w == 0 || h == 0 || w > 16384 || h > 16384 {
            return Err(format!("a {w} x {h} picture is outside what Direct3D 11 allows"));
        }
        let description = D3D11_TEXTURE2D_DESC {
            Width: w,
            Height: h,
            MipLevels: 1,
            ArraySize: 1,
            Format: format,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: (D3D11_BIND_SHADER_RESOURCE.0 | if drawable { D3D11_BIND_RENDER_TARGET.0 } else { 0 }) as u32,
            ..Default::default()
        };
        let mut texture = None;
        failed("making a picture on the graphics card", device.CreateTexture2D(&description, None, Some(&mut texture)))?;
        texture.ok_or_else(|| "the graphics card gave no picture".to_string())
    }

    unsafe fn readable(device: &ID3D11Device, texture: ID3D11Texture2D) -> Result<Texture, String> {
        let mut view = None;
        failed("making a picture readable by shaders", device.CreateShaderResourceView(&texture, None, Some(&mut view)))?;
        Ok(Texture { texture, view: view.ok_or("no view")? })
    }

    unsafe fn drawable(device: &ID3D11Device, texture: &ID3D11Texture2D) -> Result<ID3D11RenderTargetView, String> {
        let mut view = None;
        failed("making a picture drawable", device.CreateRenderTargetView(texture, None, Some(&mut view)))?;
        view.ok_or_else(|| "no view".to_string())
    }

    /// Turn one function of shaders.hlsl into the graphics card's own code.
    unsafe fn compile(entry: &[u8], kind: &[u8]) -> Result<Vec<u8>, String> {
        let (mut code, mut errors): (Option<ID3DBlob>, Option<ID3DBlob>) = (None, None);
        let result = D3DCompile(
            SHADERS.as_ptr() as *const c_void,
            SHADERS.len(),
            PCSTR::null(),
            None,
            None,
            PCSTR(entry.as_ptr()),
            PCSTR(kind.as_ptr()),
            0,
            0,
            &mut code,
            Some(&mut errors),
        );
        let bytes = |blob: &ID3DBlob| std::slice::from_raw_parts(blob.GetBufferPointer() as *const u8, blob.GetBufferSize()).to_vec();
        if let Err(error) = result {
            let why = errors.as_ref().map(|e| String::from_utf8_lossy(&bytes(e)).into_owned()).unwrap_or_default();
            return Err(format!("compiling the shaders: {error} {why}"));
        }
        code.as_ref().map(bytes).ok_or_else(|| "the shader compiler gave no code".to_string())
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn finish(
        device: ID3D11Device,
        context: ID3D11DeviceContext,
        swap: Option<IDXGISwapChain1>,
        target_texture: ID3D11Texture2D,
        target_size: (u32, u32),
        w: i32,
        h: i32,
        pixel: i32,
    ) -> Result<Gpu, String> {
        let target = Self::drawable(&device, &target_texture)?;
        let (cells_w, cells_h) = (w as u32, h as u32);

        let (mut vertex, mut scene_shader, mut final_shader) = (None, None, None);
        failed("loading a shader", device.CreateVertexShader(&Self::compile(b"vs\0", b"vs_5_0\0")?, None, Some(&mut vertex)))?;
        failed("loading a shader", device.CreatePixelShader(&Self::compile(b"ps_scene\0", b"ps_5_0\0")?, None, Some(&mut scene_shader)))?;
        failed("loading a shader", device.CreatePixelShader(&Self::compile(b"ps_final\0", b"ps_5_0\0")?, None, Some(&mut final_shader)))?;

        let description = D3D11_BUFFER_DESC {
            ByteWidth: std::mem::size_of::<Frame>() as u32,
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32,
            ..Default::default()
        };
        let mut frame = None;
        failed("making room for the frame's numbers", device.CreateBuffer(&description, None, Some(&mut frame)))?;

        let description = D3D11_SAMPLER_DESC {
            Filter: D3D11_FILTER_MIN_MAG_MIP_LINEAR,
            AddressU: D3D11_TEXTURE_ADDRESS_CLAMP,
            AddressV: D3D11_TEXTURE_ADDRESS_CLAMP,
            AddressW: D3D11_TEXTURE_ADDRESS_CLAMP,
            ComparisonFunc: D3D11_COMPARISON_NEVER,
            MaxLOD: f32::MAX,
            ..Default::default()
        };
        let mut sampler = None;
        failed("making a sampler", device.CreateSamplerState(&description, Some(&mut sampler)))?;

        let picture = |format, drawable| -> Result<Texture, String> {
            Self::readable(&device, Self::blank(&device, cells_w, cells_h, format, drawable)?)
        };
        let canvas = picture(DXGI_FORMAT_B8G8R8A8_UNORM, false)?;
        let mirror = picture(DXGI_FORMAT_R16_UINT, false)?;
        let layers = [picture(DXGI_FORMAT_B8G8R8A8_UNORM, false)?, picture(DXGI_FORMAT_B8G8R8A8_UNORM, false)?];
        let scene = picture(DXGI_FORMAT_B8G8R8A8_UNORM, true)?;
        let scene_target = Self::drawable(&device, &scene.texture)?;

        Ok(Gpu {
            target,
            target_texture,
            target_size,
            pixel: pixel.max(1),
            w: w as usize,
            h: h as usize,
            vertex: vertex.ok_or("no vertex shader")?,
            scene_shader: scene_shader.ok_or("no scene shader")?,
            final_shader: final_shader.ok_or("no final shader")?,
            frame: frame.ok_or("no frame buffer")?,
            sampler: sampler.ok_or("no sampler")?,
            smooth: true,
            canvas,
            mirror,
            layers,
            scene,
            scene_target,
            sky: None,
            // No city has this number, so the first frame sends everything.
            generation: u32::MAX,
            layer_a: Layer::new(w as usize, h as usize),
            layer_b: Layer::new(w as usize, h as usize),
            swap,
            device,
            context,
        })
    }

    /// Send a rectangle of a picture to the graphics card. `data` holds
    /// rows of `stride` items of `T`, the rectangle's first cell at
    /// `data[first]`.
    #[allow(clippy::too_many_arguments)]
    unsafe fn send<T>(&self, to: &ID3D11Texture2D, data: &[T], first: usize, stride: usize, left: usize, top: usize, right: usize, bottom: usize) {
        if right <= left || bottom <= top {
            return;
        }
        // The last row read ends here; it must be inside `data`.
        assert!(first + (bottom - top - 1) * stride + (right - left) <= data.len());
        let area = D3D11_BOX { left: left as u32, top: top as u32, front: 0, right: right as u32, bottom: bottom as u32, back: 1 };
        self.context.UpdateSubresource(
            to,
            0,
            Some(&area),
            data.as_ptr().add(first) as *const c_void,
            (stride * std::mem::size_of::<T>()) as u32,
            0,
        );
    }

    /// Send the sky of a new city: its glow, and the two cloud strips.
    unsafe fn send_sky(&mut self, scene: &Scene) -> Result<(), String> {
        let strip = scene.strip_w as usize;
        let rows = scene.mottle.len() / strip.max(1);
        if rows == 0 || scene.streaks.len() != scene.mottle.len() || scene.sky_glow.len() < self.w * rows {
            return Err("the sky is not the shape expected".to_string());
        }
        let glow = Self::readable(&self.device, Self::blank(&self.device, self.w as u32, rows as u32, DXGI_FORMAT_R32_FLOAT, false)?)?;
        let mottle = Self::readable(&self.device, Self::blank(&self.device, strip as u32, rows as u32, DXGI_FORMAT_R32_FLOAT, false)?)?;
        let streaks = Self::readable(&self.device, Self::blank(&self.device, strip as u32, rows as u32, DXGI_FORMAT_R32_FLOAT, false)?)?;
        self.send(&glow.texture, &scene.sky_glow, 0, self.w, 0, 0, self.w, rows);
        self.send(&mottle.texture, &scene.mottle, 0, strip, 0, 0, strip, rows);
        self.send(&streaks.texture, &scene.streaks, 0, strip, 0, 0, strip, rows);
        // And the fog's texture strip, which is the same for every city
        // but small enough to send with each.
        let fog = Self::readable(&self.device, Self::blank(&self.device, FOG_TW as u32, FOG_TH as u32, DXGI_FORMAT_R32_FLOAT, false)?)?;
        if scene.fog.len() == FOG_TW * FOG_TH {
            self.send(&fog.texture, &scene.fog, 0, FOG_TW, 0, 0, FOG_TW, FOG_TH);
        }
        self.sky = Some([glow, mottle, streaks, fog]);
        Ok(())
    }

    /// Send the columns `left..=right` of the lasting picture, and of the
    /// map of what the water mirrors.
    unsafe fn send_columns(&mut self, scene: &Scene, left: usize, right: usize) {
        let (left, right) = (left.min(self.w - 1), right.min(self.w - 1) + 1);
        let wide = right - left;
        // Anything nearer than this hides the smoke.
        let smoke_near = scene.plumes(false).iter().map(|p| p.z).fold(f32::INFINITY, f32::min) - SMOKE_IN_FRONT;

        // The picture, with a tag in the spare fourth byte of each cell
        // (see `canvas` in shaders.hlsl).
        let mut picture = vec![0u32; wide * self.h];
        let mut map = vec![u16::MAX; wide * self.h];
        for y in 0..self.h {
            for x in left..right {
                let i = y * self.w + x;
                // Nearer than the fog (and so than the smoke too: the fog
                // lies nearer than the chemical works), nearer than the
                // smoke only, or neither.
                let tag = match scene.depth[i] {
                    d if d == FAR_AWAY => 0u32,
                    d if d <= FOG_Z => 255,
                    d if d < smoke_near => 192,
                    _ => 128,
                };
                picture[y * wide + (x - left)] = (scene.canvas[i] & 0x00FF_FFFF) | (tag << 24);
            }
        }
        // Open water mirrors a row; water with something built over it
        // is not water any more.
        for (&cell, &row) in scene.water.iter().zip(&scene.mirror) {
            let (x, y) = (cell as usize % self.w, cell as usize / self.w);
            if x >= left && x < right && scene.depth[cell as usize] == FAR_AWAY {
                map[y * wide + (x - left)] = row;
            }
        }
        self.send(&self.canvas.texture, &picture, 0, wide, left, 0, right, self.h);
        self.send(&self.mirror.texture, &map, 0, wide, left, 0, right, self.h);
    }

    /// Send the tiles of a layer that changed this frame, in runs of
    /// neighbouring tiles.
    unsafe fn send_layer(&self, layer: &mut Layer, to: &ID3D11Texture2D) {
        let tiles_h = layer.dirty.len() / layer.tiles_w;
        for ty in 0..tiles_h {
            let mut tx = 0;
            while tx < layer.tiles_w {
                let changed = |tx: usize| layer.dirty[ty * layer.tiles_w + tx] || layer.wiped[ty * layer.tiles_w + tx];
                if !changed(tx) {
                    tx += 1;
                    continue;
                }
                let start = tx;
                while tx < layer.tiles_w && changed(tx) {
                    tx += 1;
                }
                let (left, top, _, bottom) = layer.bounds(ty * layer.tiles_w + start);
                let right = (tx * TILE).min(layer.w);
                self.send(to, &layer.pixels, top * layer.w + left, layer.w, left, top, right, bottom);
            }
        }
        layer.wiped.fill(false);
    }

    /// Draw the scene as it is this instant, and show it.
    pub fn draw(&mut self, scene: &mut Scene) -> Result<(), String> {
        if scene.cam.w as usize != self.w || scene.cam.h as usize != self.h {
            return Err("the scene changed size".to_string());
        }
        unsafe {
            // 1. Whatever of the lasting picture has changed.
            let stale = scene.stale.take();
            if scene.generation != self.generation {
                self.send_sky(scene)?;
                self.send_columns(scene, 0, self.w - 1);
                self.generation = scene.generation;
            } else if let Some((left, right)) = stale {
                self.send_columns(scene, left.max(0) as usize, right.max(0) as usize);
            }
            let Some(sky) = &self.sky else { return Err("no sky".to_string()) };

            // 2. The small moving things, drawn here on the processor
            //    into the two layers.
            let mut layer_a = std::mem::replace(&mut self.layer_a, Layer::new(0, 0));
            let mut layer_b = std::mem::replace(&mut self.layer_b, Layer::new(0, 0));
            layer_a.begin();
            // (The fog is not here: the shader draws it.)
            scene.draw_moon(&scene.depth, &mut layer_a);
            scene.draw_flashers(&scene.depth, &mut layer_a);
            scene.draw_wheels(&scene.depth, &mut layer_a);
            scene.draw_traffic(&scene.depth, &mut layer_a);
            scene.draw_clock_hands(&mut layer_a);
            self.send_layer(&mut layer_a, &self.layers[0].texture);
            layer_b.begin();
            scene.draw_blimps(&scene.depth, &mut layer_b);
            self.send_layer(&mut layer_b, &self.layers[1].texture);
            self.layer_a = layer_a;
            self.layer_b = layer_b;

            // 3. This frame's numbers.
            let plumes = if scene.settings.get(cfg::SMOKE) != 0 { scene.plumes(true) } else { Vec::new() };
            let count = plumes.len().min(MAX_PLUMES);
            let mut frame = Frame {
                size: [self.w as f32, self.h as f32, scene.cam.horizon, (self.h as f32 / 540.0).max(1.0)],
                clock: [scene.drift_offset(), scene.age, scene.drift_clock, (scene.fade() * 256.0).floor().min(256.0)],
                misc: [scene.strip_w as f32, self.pixel as f32, count as f32, (scene.mottle.len() / scene.strip_w as usize) as f32],
                seeds: [scene.sky_seed, self.smooth as u32, FOG_SEED, 0],
                fog_a: [
                    scene.cam.sy(0.0, FOG_Z),
                    scene.cam.scale(FOG_Z),
                    scene.drift_clock,
                    if scene.settings.get(cfg::FOG) != 0 { 1.0 } else { 0.0 },
                ],
                fog_b: [FOG_TOP, FOG_WIND, FOG_BANK, FOG_THICK],
                fog_c: [FOG_PER_UNIT, FOG_TW as f32, FOG_TH as f32, 0.0],
                fog_colour: colour(FOG_COLOUR),
                mist_a: [MIST_NEAR, MIST_FAR, MIST_HIGH, scene.cam.eye],
                mist_b: [scene.cam.focal, scene.cam.centre, MIST_THICK, MIST_DEPTH],
                sky_dark: colour(SKY_DARK),
                sky_red: colour(SKY_RED),
                sky_cloud: colour(SKY_CLOUD),
                smoke: colour(SMOKE),
                smoke_thin: colour(SMOKE_THIN),
                ..Default::default()
            };
            for (n, plume) in plumes.iter().take(count).enumerate() {
                frame.plume_seed[n] = plume.seed;
                frame.plume_a[n] = [plume.sx, plume.sy, plume.rise, plume.blow];
                frame.plume_b[n] = [plume.thin, plume.wide, 0.0, 0.0];
            }
            self.context.UpdateSubresource(&self.frame, 0, None, &frame as *const Frame as *const c_void, 0, 0);

            // 4. The two passes.
            let context = &self.context;
            context.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            context.VSSetShader(&self.vertex, None);
            context.PSSetConstantBuffers(0, Some(&[Some(self.frame.clone())]));
            context.PSSetSamplers(0, Some(&[Some(self.sampler.clone())]));
            let view = |texture: &Texture| Some(texture.view.clone());
            let pictures = [
                view(&self.canvas),
                view(&sky[0]),
                view(&sky[1]),
                view(&sky[2]),
                view(&self.mirror),
                view(&self.layers[0]),
                view(&self.layers[1]),
            ];
            let viewport = |w: f32, h: f32| D3D11_VIEWPORT { TopLeftX: 0.0, TopLeftY: 0.0, Width: w, Height: h, MinDepth: 0.0, MaxDepth: 1.0 };

            // Pass 1 draws the hidden picture, so nothing may be reading
            // it: slot 7 is emptied first.
            context.PSSetShaderResources(7, Some(&[None]));
            context.OMSetRenderTargets(Some(&[Some(self.scene_target.clone())]), None);
            context.RSSetViewports(Some(&[viewport(self.w as f32, self.h as f32)]));
            context.PSSetShaderResources(0, Some(&pictures));
            context.PSSetShaderResources(8, Some(&[view(&sky[3])]));
            context.PSSetShader(&self.scene_shader, None);
            context.Draw(3, 0);

            // Pass 2 reads it, and draws the screen.
            context.OMSetRenderTargets(Some(&[Some(self.target.clone())]), None);
            context.RSSetViewports(Some(&[viewport(self.target_size.0 as f32, self.target_size.1 as f32)]));
            context.PSSetShaderResources(7, Some(&[view(&self.scene)]));
            context.PSSetShader(&self.final_shader, None);
            context.Draw(3, 0);
            context.PSSetShaderResources(7, Some(&[None]));

            // 5. Show it. (Without waiting for the screen's refresh: the
            //    host's own timer sets the pace, and with several
            //    monitors each wait would hold up the others.)
            if let Some(swap) = &self.swap {
                failed("showing the frame", swap.Present(0, DXGI_PRESENT(0)).ok())?;
            }
        }
        Ok(())
    }

    /// Fetch what was last drawn, as 0x00RRGGBB cells. Only for a hidden
    /// picture (`offscreen`).
    pub fn read_back(&self) -> Result<Vec<u32>, String> {
        unsafe {
            let (w, h) = self.target_size;
            // A picture the processor may read: the graphics card copies
            // the drawn one into it.
            let description = D3D11_TEXTURE2D_DESC {
                Width: w,
                Height: h,
                MipLevels: 1,
                ArraySize: 1,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                Usage: D3D11_USAGE_STAGING,
                CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
                ..Default::default()
            };
            let mut copy = None;
            failed("making a readable copy", self.device.CreateTexture2D(&description, None, Some(&mut copy)))?;
            let copy = copy.ok_or("no copy")?;
            self.context.CopyResource(&copy, &self.target_texture);
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            failed("reading the copy", self.context.Map(&copy, 0, D3D11_MAP_READ, 0, Some(&mut mapped)))?;
            let mut out = vec![0u32; (w * h) as usize];
            for y in 0..h as usize {
                // Rows on the graphics card may be padded: `RowPitch` is
                // the real distance from one row to the next, in bytes.
                let row = std::slice::from_raw_parts((mapped.pData as *const u8).add(y * mapped.RowPitch as usize) as *const u32, w as usize);
                for (to, &from) in out[y * w as usize..(y + 1) * w as usize].iter_mut().zip(row) {
                    *to = from & 0x00FF_FFFF;
                }
            }
            self.context.Unmap(&copy, 0);
            Ok(out)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::pack;
    use super::*;

    /// Lay one cell of a layer over one cell of a picture, the way the
    /// shaders do: `layer + picture * (1 - solid)`.
    fn over(under: u32, layer: u32) -> u32 {
        let solid = (layer >> 24) as f32 / 255.0;
        let channel = |shift: u32| ((layer >> shift) & 0xFF) as f32 + ((under >> shift) & 0xFF) as f32 * (1.0 - solid);
        pack([channel(16), channel(8), channel(0)])
    }

    #[test]
    fn a_layer_laid_over_a_picture_matches_drawing_straight_onto_it() {
        // Draw the same things onto a plain picture and onto a layer;
        // laying the layer over the picture's starting colour must give
        // the same result, to within the rounding of one step in 255.
        let start = 0x0030_5080u32;
        let mut direct = vec![start; 64 * 64];
        let mut layer = Layer::new(64, 64);
        let steps: [(usize, Rgb, f32); 4] =
            [(5, [200.0, 100.0, 50.0], 1.0), (6, [200.0, 100.0, 50.0], 0.5), (7, [10.0, 240.0, 30.0], 0.25), (7, [250.0, 0.0, 0.0], 0.6)];
        for (i, colour, cover) in steps {
            direct[..].blend(i, colour, cover);
            layer.blend(i, colour, cover);
        }
        direct[..].light(9, [40.0, 30.0, 20.0]);
        layer.light(9, [40.0, 30.0, 20.0]);
        for i in [5, 6, 7, 9, 20] {
            let laid = over(start, layer.pixels[i]);
            for shift in [0, 8, 16] {
                let (a, b) = (((laid >> shift) & 0xFF) as i32, ((direct[i] >> shift) & 0xFF) as i32);
                assert!((a - b).abs() <= 2, "cell {i}: layer gives {laid:06x}, direct {:06x}", direct[i]);
            }
        }
        // Only the tile that was drawn on is marked, and wiping it
        // empties it and remembers that it must be sent once more.
        assert_eq!(layer.dirty.iter().filter(|&&d| d).count(), 1);
        layer.begin();
        assert!(layer.pixels.iter().all(|&p| p == 0));
        assert!(layer.wiped[0] && !layer.dirty[0]);
    }
}
