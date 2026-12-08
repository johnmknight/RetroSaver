//! Lunar Orbit on the graphics card.
//!
//! Far simpler than Gotham Skyline's (gotham/gpu.rs), whose pattern it
//! follows: there is nothing for the processor to paint, so there is one
//! shader pass that draws every pixel of the screen straight into the
//! window's screen picture. What goes across:
//!
//!   - once, when the saver starts: the heights, 2240 x 5760 16-bit
//!     integers (25.8 MB), as a texture the shader reads with `Load`; the
//!     photo, the same size at one byte a texel (12.9 MB), if the settings
//!     show it; and the note's letters, if something is missing;
//!   - every frame: twelve numbers (`Frame`): the screen's size, the zoom,
//!     how far the ground has travelled, the contour interval, the
//!     brightness, which way the ground moves, the photo mix, and where
//!     the note is.
//!
//! IF ANYTHING HERE FAILS (no Direct3D 11, a driver error, a lost device)
//! the caller falls back for good to the processor's drawing, which is the
//! same picture (lunar.rs, `shade`), only slower.

use std::ffi::c_void;

use windows::core::PCSTR;
use windows::Win32::Foundation::{HMODULE, HWND};
use windows::Win32::Graphics::Direct3D::Fxc::D3DCompile;
use windows::Win32::Graphics::Direct3D::{ID3DBlob, D3D_DRIVER_TYPE_HARDWARE, D3D_FEATURE_LEVEL_11_0, D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST};
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;

use super::lander::{attitude_matrix, jets, nozzles, pods, turn_allowed, Frames, Mesh, Pose, ENGINES, NOZZLES};
use super::text::Note;
use super::{View, STRIP_H, STRIP_W};

const SHADERS: &str = include_str!("shaders.hlsl");

/// Turn any Windows error into a line of text saying what was being done.
fn failed<T>(doing: &str, result: windows::core::Result<T>) -> Result<T, String> {
    result.map_err(|error| format!("{doing}: {error}"))
}

// ---------------------------------------------------------------------------
// Timing a real run (off unless asked for)
// ---------------------------------------------------------------------------

/// Set this environment variable to a folder, and each window of the saver
/// writes `lunar-timing-<w>x<h>.txt` there, rewritten every 50 frames. Only
/// `scripts/test-lunar.ps1` sets it; in normal use nothing is measured.
const TIMING_VARIABLE: &str = "RETROSAVER_LUNAR_TIMING";

/// How many frames' timestamps are in flight at once. The graphics card
/// works behind the processor, so a frame's times are read this many
/// frames later, when they are certainly ready, rather than waited for.
const RING: usize = 8;

/// Measures, for every frame drawn on a window:
///   - how long the graphics card itself spent drawing it, from two
///     timestamps the card writes before and after the draw (the only true
///     measure: the processor merely hands the work over);
///   - how long the processor spent in `draw` (sending the numbers, the
///     draw call, `Present`);
///   - the time from one frame to the next, which is the frame rate the
///     host's timer actually achieves.
struct Timing {
    file: std::path::PathBuf,
    size: (u32, u32),
    /// Each set: "is the card's clock steady" (disjoint), start, end.
    sets: Vec<[ID3D11Query; 3]>,
    issued: [bool; RING],
    frame: usize,
    card_ms: Vec<f64>,
    call_ms: Vec<f64>,
    gap_ms: Vec<f64>,
    last: Option<std::time::Instant>,
}

impl Timing {
    unsafe fn new(device: &ID3D11Device, size: (u32, u32)) -> Option<Timing> {
        let folder = std::env::var_os(TIMING_VARIABLE)?;
        let make = |kind| {
            let mut query = None;
            device.CreateQuery(&D3D11_QUERY_DESC { Query: kind, MiscFlags: 0 }, Some(&mut query)).ok()?;
            query
        };
        let mut sets = Vec::with_capacity(RING);
        for _ in 0..RING {
            sets.push([make(D3D11_QUERY_TIMESTAMP_DISJOINT)?, make(D3D11_QUERY_TIMESTAMP)?, make(D3D11_QUERY_TIMESTAMP)?]);
        }
        Some(Timing {
            file: std::path::PathBuf::from(folder).join(format!("lunar-timing-{}x{}.txt", size.0, size.1)),
            size,
            sets,
            issued: [false; RING],
            frame: 0,
            card_ms: Vec::new(),
            call_ms: Vec::new(),
            gap_ms: Vec::new(),
            last: None,
        })
    }

    /// Ask the card for one query's answer without waiting: the raw result
    /// is needed, because the bindings turn "not ready yet" (S_FALSE) into
    /// success.
    unsafe fn answer<T: Default>(context: &ID3D11DeviceContext, query: &ID3D11Query) -> Option<T> {
        use windows::core::Interface;
        let mut value = T::default();
        let result = (Interface::vtable(context).GetData)(
            Interface::as_raw(context),
            Interface::as_raw(query),
            &mut value as *mut T as *mut c_void,
            std::mem::size_of::<T>() as u32,
            0,
        );
        (result.0 == 0).then_some(value)
    }

    /// Read the oldest set in the ring, if it was used, before it is used
    /// again.
    unsafe fn collect(&mut self, context: &ID3D11DeviceContext, slot: usize) {
        if !self.issued[slot] {
            return;
        }
        self.issued[slot] = false;
        let [disjoint, start, end] = &self.sets[slot];
        let (Some(clock), Some(t0), Some(t1)) = (
            Self::answer::<D3D11_QUERY_DATA_TIMESTAMP_DISJOINT>(context, disjoint),
            Self::answer::<u64>(context, start),
            Self::answer::<u64>(context, end),
        ) else {
            return;
        };
        // "Disjoint" means the card's clock changed speed during the frame
        // (power saving, say): that frame's numbers mean nothing.
        if clock.Disjoint.as_bool() || clock.Frequency == 0 || t1 < t0 {
            return;
        }
        self.card_ms.push((t1 - t0) as f64 * 1000.0 / clock.Frequency as f64);
    }

    /// Write what has been measured so far, every 50 frames. (Rewritten
    /// rather than written once at the end, because when a screensaver ends
    /// only the window that saw the key press is closed properly; the rest
    /// end with the program.)
    fn report(&self) {
        if self.frame % 50 != 0 || self.card_ms.is_empty() {
            return;
        }
        let summary = |values: &[f64]| {
            let mut v = values.to_vec();
            v.sort_by(|a, b| a.total_cmp(b));
            let at = |q: f64| v[((v.len() - 1) as f64 * q).round() as usize];
            format!("median {:.3}, 95% {:.3}, worst {:.3} ms", at(0.5), at(0.95), at(1.0))
        };
        let text = format!(
            "{}x{} pixels, {} frames\ngraphics card drawing a frame: {}\nprocessor handing it over (draw + Present): {}\nframe to frame: {}\n",
            self.size.0,
            self.size.1,
            self.frame,
            summary(&self.card_ms),
            summary(&self.call_ms),
            if self.gap_ms.is_empty() { "-".to_string() } else { summary(&self.gap_ms) },
        );
        let _ = std::fs::write(&self.file, text);
    }
}

/// Must match `cbuffer Frame` in shaders.hlsl field for field.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Frame {
    size: [f32; 4],
    look: [f32; 4],
    note: [f32; 4],
    /// The lander's square: centre x, y and side in pixels, and its frame
    /// (heading, with a fraction toward the next).
    lander: [f32; 4],
    /// 1 if it is flying (else 0), the number of frames, unused, unused.
    lander_b: [f32; 4],
}

pub struct Gpu {
    device: ID3D11Device,
    context: ID3D11DeviceContext,
    /// The window's chain of screen pictures, or `None` when drawing to a
    /// hidden picture for checking.
    swap: Option<IDXGISwapChain1>,
    target: ID3D11RenderTargetView,
    target_texture: ID3D11Texture2D,
    target_size: (u32, u32),
    vertex: ID3D11VertexShader,
    pixel: ID3D11PixelShader,
    frame: ID3D11Buffer,
    /// Slots t0, t1, t2: the heights, the photo, the note's letters.
    /// Slots t3 and t4: the lander's textured frames and its blueprint
    /// lines, each a column of frames one above the next.
    textures: [ID3D11ShaderResourceView; 5],
    /// Smooth sampling of the lander's frames, which are drawn larger or
    /// smaller than they were rendered.
    sampler: ID3D11SamplerState,
    /// How many frames the lander has (0 for none).
    lander_frames: usize,
    /// The live 3D lander's own little pass, when its model is there.
    live: Option<Live>,
    /// The note's size in pixels, or (0, 0) when there is none.
    note_size: (i32, i32),
    /// Only when asked for, and only on a window (see `Timing`).
    timing: Option<Timing>,
}

impl Gpu {
    /// Set up to draw into a window of `w` x `h` pixels.
    pub fn for_window(window: isize, w: i32, h: i32, heights: &[i16], photo: Option<&[u8]>, note: Option<&Note>, lander: Option<&Frames>, mesh: Option<&Mesh>) -> Result<Gpu, String> {
        unsafe {
            let (device, context) = Self::device()?;
            let factory: IDXGIFactory2 = failed("finding the display system", CreateDXGIFactory1())?;
            let description = DXGI_SWAP_CHAIN_DESC1 {
                Width: w.max(1) as u32,
                Height: h.max(1) as u32,
                // An ordinary (not sRGB) picture: the shader's sums are
                // made on the stored values, as the reference's were.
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
            Self::finish(device, context, Some(swap), back, (size.Width, size.Height), heights, photo, note, lander, mesh)
        }
    }

    /// Set up to draw into a hidden picture instead, so the result can be
    /// read back and compared.
    pub fn offscreen(w: i32, h: i32, heights: &[i16], photo: Option<&[u8]>, note: Option<&Note>, lander: Option<&Frames>, mesh: Option<&Mesh>) -> Result<Gpu, String> {
        unsafe {
            let (device, context) = Self::device()?;
            let description = D3D11_TEXTURE2D_DESC {
                Width: w as u32,
                Height: h as u32,
                MipLevels: 1,
                ArraySize: 1,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                Usage: D3D11_USAGE_DEFAULT,
                BindFlags: D3D11_BIND_RENDER_TARGET.0 as u32,
                ..Default::default()
            };
            let mut target = None;
            failed("making a hidden picture", device.CreateTexture2D(&description, None, Some(&mut target)))?;
            let target = target.ok_or("no hidden picture")?;
            Self::finish(device, context, None, target, (w as u32, h as u32), heights, photo, note, lander, mesh)
        }
    }

    /// A picture sent once and never changed ("immutable"), readable by the
    /// shader: `w` x `h` texels in `format`, one item of `data` each.
    unsafe fn fixed<T>(device: &ID3D11Device, w: usize, h: usize, format: DXGI_FORMAT, data: &[T], doing: &str) -> Result<ID3D11ShaderResourceView, String> {
        // Direct3D 11 promises pictures up to 16384 a side; the data must
        // be at least as long as the picture.
        if w == 0 || h == 0 || w > 16384 || h > 16384 || data.len() < w * h {
            return Err(format!("{doing}: a {w} x {h} picture from {} items will not do", data.len()));
        }
        let description = D3D11_TEXTURE2D_DESC {
            Width: w as u32,
            Height: h as u32,
            MipLevels: 1,
            ArraySize: 1,
            Format: format,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Usage: D3D11_USAGE_IMMUTABLE,
            BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
            ..Default::default()
        };
        let initial = D3D11_SUBRESOURCE_DATA {
            pSysMem: data.as_ptr() as *const c_void,
            SysMemPitch: (w * std::mem::size_of::<T>()) as u32,
            SysMemSlicePitch: 0,
        };
        let mut texture = None;
        failed(doing, device.CreateTexture2D(&description, Some(&initial), Some(&mut texture)))?;
        let texture = texture.ok_or_else(|| format!("{doing}: no texture"))?;
        let mut view = None;
        failed(doing, device.CreateShaderResourceView(&texture, None, Some(&mut view)))?;
        view.ok_or_else(|| format!("{doing}: no view"))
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

    unsafe fn finish(
        device: ID3D11Device,
        context: ID3D11DeviceContext,
        swap: Option<IDXGISwapChain1>,
        target_texture: ID3D11Texture2D,
        target_size: (u32, u32),
        heights: &[i16],
        photo: Option<&[u8]>,
        note: Option<&Note>,
        lander: Option<&Frames>,
        mesh: Option<&Mesh>,
    ) -> Result<Gpu, String> {
        if heights.len() != STRIP_W * STRIP_H {
            return Err("the heights are not the size expected".to_string());
        }
        let mut target = None;
        failed("making the picture drawable", device.CreateRenderTargetView(&target_texture, None, Some(&mut target)))?;

        let (mut vertex, mut pixel) = (None, None);
        failed("loading a shader", device.CreateVertexShader(&Self::compile(b"vs\0", b"vs_5_0\0")?, None, Some(&mut vertex)))?;
        failed("loading a shader", device.CreatePixelShader(&Self::compile(b"ps\0", b"ps_5_0\0")?, None, Some(&mut pixel)))?;

        let description = D3D11_BUFFER_DESC {
            ByteWidth: std::mem::size_of::<Frame>() as u32,
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32,
            ..Default::default()
        };
        let mut frame = None;
        failed("making room for the frame's numbers", device.CreateBuffer(&description, None, Some(&mut frame)))?;

        // The heights: 2240 x 5760 is well inside Direct3D 11's 16384 a
        // side. Kept as the 16-bit integers they are, which is half the
        // memory of floats and exactly what was measured; the shader halves
        // them into metres.
        let heights = Self::fixed(&device, STRIP_W, STRIP_H, DXGI_FORMAT_R16_SINT, heights, "sending the heights to the graphics card")?;
        // The photo, one byte a texel, which the shader reads as 0 to 1
        // ("UNORM"). A single dark texel when there is none: the mix is
        // then 0 and the shader never reads it.
        let photo = match photo {
            Some(photo) if photo.len() == STRIP_W * STRIP_H => Self::fixed(&device, STRIP_W, STRIP_H, DXGI_FORMAT_R8_UNORM, photo, "sending the photo to the graphics card")?,
            Some(_) => return Err("the photo is not the size expected".to_string()),
            None => Self::fixed(&device, 1, 1, DXGI_FORMAT_R8_UNORM, &[0u8], "making an empty photo")?,
        };
        let (letters, note_size) = match note {
            // The note's ink coverage, 0 to 255 a pixel, read as 0 to 1.
            Some(n) => (Self::fixed(&device, n.w as usize, n.h as usize, DXGI_FORMAT_R8_UNORM, &n.mask, "sending the note")?, (n.w, n.h)),
            None => (Self::fixed(&device, 1, 1, DXGI_FORMAT_R8_UNORM, &[0u8], "making an empty note")?, (0, 0)),
        };
        // The lander's frames as two tall pictures, each frame directly
        // below the last (16 frames of 384 is 384 x 6144, well inside
        // 16384). Empty pictures when it does not fly.
        let (lander_tex, lander_lines, lander_frames) = match lander {
            Some(f) => (
                Self::fixed(&device, f.size, f.size * f.count, DXGI_FORMAT_R8G8B8A8_UNORM, &f.textured.chunks_exact(4).map(|p| u32::from_le_bytes([p[0], p[1], p[2], p[3]])).collect::<Vec<u32>>(), "sending the lander")?,
                Self::fixed(&device, f.size, f.size * f.count, DXGI_FORMAT_R8_UNORM, &f.lines, "sending the lander's drawing")?,
                f.count,
            ),
            None => (
                Self::fixed(&device, 1, 1, DXGI_FORMAT_R8G8B8A8_UNORM, &[0u32], "making an empty lander")?,
                Self::fixed(&device, 1, 1, DXGI_FORMAT_R8_UNORM, &[0u8], "making an empty lander drawing")?,
                0,
            ),
        };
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

        Ok(Gpu {
            target: target.ok_or("no target view")?,
            target_texture,
            target_size,
            vertex: vertex.ok_or("no vertex shader")?,
            pixel: pixel.ok_or("no pixel shader")?,
            frame: frame.ok_or("no frame buffer")?,
            textures: [heights, photo, letters, lander_tex, lander_lines],
            sampler: sampler.ok_or("no sampler")?,
            lander_frames,
            live: match mesh { Some(m) if lander_frames > 0 => Some(Live::new(&device, m)?), _ => None },
            note_size,
            timing: if swap.is_some() { Timing::new(&device, target_size) } else { None },
            swap,
            device,
            context,
        })
    }

    /// Draw the view as it is this instant, with the note's corner at
    /// `note_at` if there is a note, and show it.
    pub fn draw(&mut self, view: &View, note_at: Option<(i32, i32)>, lander: Option<Pose>) -> Result<(), String> {
        // The live model is drawn only while the lander is on screen and
        // the photographs show at all (otherwise only its drawing is seen),
        // turned only as far as 	urn_allowed lets it.
        let live_pose = match (lander, &self.live) {
            (Some(p), Some(_)) if view.mix > 0.0 => Some((p, turn_allowed(view.mix))),
            _ => None,
        };
        let (lander, lander_b) = match lander {
            Some(p) if self.lander_frames > 0 => ([p.cx, p.cy, p.size, p.frame], [1.0, self.lander_frames as f32, if live_pose.is_some() { 1.0 } else { 0.0 }, LIVE_ZOOM]),
            _ => ([0.0; 4], [0.0; 4]),
        };
        let note = match note_at {
            Some((left, top)) if self.note_size.0 > 0 => [left as f32, top as f32, self.note_size.0 as f32, self.note_size.1 as f32],
            _ => [0.0; 4],
        };
        let frame = Frame {
            size: [view.w as f32, view.h as f32, view.scale, view.run],
            look: [view.interval, view.brightness, view.direction as f32, view.mix],
            note,
            lander,
            lander_b,
        };
        let called = std::time::Instant::now();
        unsafe {
            let context = &self.context;
            // When timing: this frame's set of queries, after reading what
            // the set last measured (RING frames ago).
            let slot = self.timing.as_ref().map(|t| t.frame % RING);
            if let (Some(timing), Some(slot)) = (self.timing.as_mut(), slot) {
                timing.collect(context, slot);
                context.Begin(&timing.sets[slot][0]);
                context.End(&timing.sets[slot][1]);
            }
            // First the live lander into its own picture, if it is wanted.
            if let (Some((pose, gate)), Some(live)) = (live_pose, &self.live) {
                live.draw(context, &self.sampler, &pose, gate);
            }
            context.UpdateSubresource(&self.frame, 0, None, &frame as *const Frame as *const c_void, 0, 0);
            context.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            context.VSSetShader(&self.vertex, None);
            context.PSSetShader(&self.pixel, None);
            context.PSSetConstantBuffers(0, Some(&[Some(self.frame.clone())]));
            // Slot t3 is the coloured lander: the live picture when it was
            // drawn, else the still frame; t5 is always the still frame,
            // whose outline is the blueprint's body.
            let [heights, photo, letters, still, lines] = self.textures.clone();
            let colour = match (&self.live, live_pose) {
                (Some(live), Some(_)) => live.picture_read.clone(),
                _ => still.clone(),
            };
            context.PSSetShaderResources(0, Some(&[Some(heights), Some(photo), Some(letters), Some(colour), Some(lines), Some(still)]));
            context.PSSetSamplers(0, Some(&[Some(self.sampler.clone())]));
            context.OMSetRenderTargets(Some(&[Some(self.target.clone())]), None);
            let (w, h) = self.target_size;
            context.RSSetViewports(Some(&[D3D11_VIEWPORT { TopLeftX: 0.0, TopLeftY: 0.0, Width: w as f32, Height: h as f32, MinDepth: 0.0, MaxDepth: 1.0 }]));
            context.Draw(3, 0);
            if let (Some(timing), Some(slot)) = (self.timing.as_mut(), slot) {
                context.End(&timing.sets[slot][2]);
                context.End(&timing.sets[slot][0]);
                timing.issued[slot] = true;
            }

            // Show it, without waiting for the screen's refresh: the host's
            // own timer sets the pace, and with several monitors each wait
            // would hold up the others.
            if let Some(swap) = &self.swap {
                failed("showing the frame", swap.Present(0, DXGI_PRESENT(0)).ok())?;
            }
        }
        if let Some(timing) = self.timing.as_mut() {
            let now = std::time::Instant::now();
            timing.call_ms.push(now.duration_since(called).as_secs_f64() * 1e3);
            if let Some(last) = timing.last {
                timing.gap_ms.push(now.duration_since(last).as_secs_f64() * 1e3);
            }
            timing.last = Some(now);
            timing.frame += 1;
            timing.report();
        }
        Ok(())
    }

    /// Fetch what was last drawn, as 0x00RRGGBB pixels. Only for a hidden
    /// picture (`offscreen`).
    pub fn read_back(&self) -> Result<Vec<u32>, String> {
        unsafe {
            let (w, h) = self.target_size;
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

// ---------------------------------------------------------------------------
// The live 3D lander
// ---------------------------------------------------------------------------

/// How big the live lander's own picture is. Drawn at this size and shrunk
/// to the lander's size on screen through mipmaps, which smooths its edges
/// (several pixels of the picture to one of the screen).
const LIVE_SIZE: u32 = 1024;

/// How much of the live picture the still's square takes, across: the
/// rest is room for the lander to turn and tilt further than the still was
/// framed for, and for its thrusters' plumes. The main pass samples the
/// picture to match (`lander_b.w`).
const LIVE_ZOOM: f32 = 0.5;

static CLOCK: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();

/// The side jets' nozzles, and the four main engines after them. Must match
/// the arrays' size in `cbuffer LanderFrame`.
const JETS: usize = NOZZLES + ENGINES.len();

/// Must match `cbuffer LanderFrame` in shaders.hlsl.
#[repr(C)]
#[derive(Clone, Copy)]
struct LiveFrame {
    clip: [f32; 16],
    toward_sun: [f32; 4],
    /// The attitude: the rows of its turn (the fourth of each unused).
    turn: [[f32; 4]; 3],
    /// LIVE_ZOOM, a clock in seconds (for flicker), the main engine bell's
    /// heat (0 to 1), unused.
    zoom: [f32; 4],
    /// The thruster pods: centre, and 0.
    pods: [[f32; 4]; 4],
    /// Each nozzle: where, and how hard it fires (0 for not). The last four
    /// are the main engines.
    jet_at: [[f32; 4]; JETS],
    /// Each nozzle: the way its plume points, and a number of its own for
    /// its flicker.
    jet_out: [[f32; 4]; JETS],
    /// Each nozzle's cloud of recent exhaust: how much, how old (0 to 1),
    /// unused, unused (see `Pose::puffs`).
    jet_puff: [[f32; 4]; JETS],
}

/// The live model's pass: its mesh and texture on the graphics card, and
/// the picture it is drawn into (with a depth buffer, so nearer parts hide
/// farther ones), which the main pass then lays over the map exactly as it
/// lays the still frame.
struct Live {
    vertex: ID3D11VertexShader,
    pixel: ID3D11PixelShader,
    layout: ID3D11InputLayout,
    vertices: ID3D11Buffer,
    indices: ID3D11Buffer,
    index_count: u32,
    texture: ID3D11ShaderResourceView,
    picture: ID3D11Texture2D,
    picture_target: ID3D11RenderTargetView,
    picture_read: ID3D11ShaderResourceView,
    depth: ID3D11DepthStencilView,
    raster: ID3D11RasterizerState,
    depth_state: ID3D11DepthStencilState,
    frame: ID3D11Buffer,
    clip: [f32; 16],
    toward_sun: [f32; 3],
    /// The thruster pods (solid, like the model) and their plumes (light,
    /// added over what is behind, hidden by nearer parts of the lander).
    pod_vertex: ID3D11VertexShader,
    pod_pixel: ID3D11PixelShader,
    plume_vertex: ID3D11VertexShader,
    plume_pixel: ID3D11PixelShader,
    plume_depth: ID3D11DepthStencilState,
    plume_blend: ID3D11BlendState,
}

impl Live {
    unsafe fn new(device: &ID3D11Device, mesh: &Mesh) -> Result<Live, String> {
        let vertex_code = Gpu::compile(b"vs_lander\0", b"vs_5_0\0")?;
        let (mut vertex, mut pixel, mut layout) = (None, None, None);
        failed("loading the lander's shader", device.CreateVertexShader(&vertex_code, None, Some(&mut vertex)))?;
        failed("loading the lander's shader", device.CreatePixelShader(&Gpu::compile(b"ps_lander\0", b"ps_5_0\0")?, None, Some(&mut pixel)))?;
        let (mut pod_vertex, mut pod_pixel, mut plume_vertex, mut plume_pixel) = (None, None, None, None);
        failed("loading the thrusters' shaders", device.CreateVertexShader(&Gpu::compile(b"vs_pod\0", b"vs_5_0\0")?, None, Some(&mut pod_vertex)))?;
        failed("loading the thrusters' shaders", device.CreatePixelShader(&Gpu::compile(b"ps_pod\0", b"ps_5_0\0")?, None, Some(&mut pod_pixel)))?;
        failed("loading the thrusters' shaders", device.CreateVertexShader(&Gpu::compile(b"vs_plume\0", b"vs_5_0\0")?, None, Some(&mut plume_vertex)))?;
        failed("loading the thrusters' shaders", device.CreatePixelShader(&Gpu::compile(b"ps_plume\0", b"ps_5_0\0")?, None, Some(&mut plume_pixel)))?;
        let element = |name: &'static [u8], format, offset| D3D11_INPUT_ELEMENT_DESC {
            SemanticName: PCSTR(name.as_ptr()),
            SemanticIndex: 0,
            Format: format,
            InputSlot: 0,
            AlignedByteOffset: offset,
            InputSlotClass: D3D11_INPUT_PER_VERTEX_DATA,
            InstanceDataStepRate: 0,
        };
        let elements = [
            element(b"POSITION\0", DXGI_FORMAT_R32G32B32_FLOAT, 0),
            element(b"NORMAL\0", DXGI_FORMAT_R32G32B32_FLOAT, 12),
            element(b"TEXCOORD\0", DXGI_FORMAT_R32G32_FLOAT, 24),
        ];
        failed("describing the lander's vertices", device.CreateInputLayout(&elements, &vertex_code, Some(&mut layout)))?;

        let buffer = |bytes: &[u8], bind: D3D11_BIND_FLAG, doing: &str| -> Result<ID3D11Buffer, String> {
            let description = D3D11_BUFFER_DESC {
                ByteWidth: bytes.len() as u32,
                Usage: D3D11_USAGE_IMMUTABLE,
                BindFlags: bind.0 as u32,
                ..Default::default()
            };
            let initial = D3D11_SUBRESOURCE_DATA { pSysMem: bytes.as_ptr() as *const c_void, SysMemPitch: 0, SysMemSlicePitch: 0 };
            let mut made = None;
            failed(doing, device.CreateBuffer(&description, Some(&initial), Some(&mut made)))?;
            made.ok_or_else(|| format!("{doing}: none"))
        };
        let vertex_bytes = std::slice::from_raw_parts(mesh.vertices.as_ptr() as *const u8, mesh.vertices.len() * 4);
        let index_bytes = std::slice::from_raw_parts(mesh.indices.as_ptr() as *const u8, mesh.indices.len() * 4);
        let vertices = buffer(vertex_bytes, D3D11_BIND_VERTEX_BUFFER, "sending the lander's vertices")?;
        let indices = buffer(index_bytes, D3D11_BIND_INDEX_BUFFER, "sending the lander's triangles")?;
        let texels: Vec<u32> = mesh.texture.chunks_exact(4).map(|p| u32::from_le_bytes([p[0], p[1], p[2], p[3]])).collect();
        let texture = Gpu::fixed(device, mesh.texture_size, mesh.texture_size, DXGI_FORMAT_R8G8B8A8_UNORM, &texels, "sending the lander's texture")?;

        // Its picture, with a full set of mipmaps made after each drawing.
        let description = D3D11_TEXTURE2D_DESC {
            Width: LIVE_SIZE,
            Height: LIVE_SIZE,
            MipLevels: 0,
            ArraySize: 1,
            Format: DXGI_FORMAT_R8G8B8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: (D3D11_BIND_RENDER_TARGET.0 | D3D11_BIND_SHADER_RESOURCE.0) as u32,
            MiscFlags: D3D11_RESOURCE_MISC_GENERATE_MIPS.0 as u32,
            ..Default::default()
        };
        let mut picture = None;
        failed("making the lander's picture", device.CreateTexture2D(&description, None, Some(&mut picture)))?;
        let picture = picture.ok_or("no lander picture")?;
        let (mut picture_target, mut picture_read) = (None, None);
        failed("making the lander's picture drawable", device.CreateRenderTargetView(&picture, None, Some(&mut picture_target)))?;
        failed("making the lander's picture readable", device.CreateShaderResourceView(&picture, None, Some(&mut picture_read)))?;

        let description = D3D11_TEXTURE2D_DESC {
            Width: LIVE_SIZE,
            Height: LIVE_SIZE,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_D32_FLOAT,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: D3D11_BIND_DEPTH_STENCIL.0 as u32,
            ..Default::default()
        };
        let (mut depth_texture, mut depth) = (None, None);
        failed("making the lander's depth buffer", device.CreateTexture2D(&description, None, Some(&mut depth_texture)))?;
        failed("making the lander's depth buffer usable", device.CreateDepthStencilView(&depth_texture.ok_or("no depth")?, None, Some(&mut depth)))?;

        // Both faces of every triangle drawn: which way round a generated
        // model's triangles are wound is not something to rely on.
        let description = D3D11_RASTERIZER_DESC { FillMode: D3D11_FILL_SOLID, CullMode: D3D11_CULL_NONE, DepthClipEnable: true.into(), ..Default::default() };
        let mut raster = None;
        failed("setting how the lander is drawn", device.CreateRasterizerState(&description, Some(&mut raster)))?;
        let description = D3D11_DEPTH_STENCIL_DESC { DepthEnable: true.into(), DepthWriteMask: D3D11_DEPTH_WRITE_MASK_ALL, DepthFunc: D3D11_COMPARISON_LESS, ..Default::default() };
        let mut depth_state = None;
        failed("setting the lander's depth test", device.CreateDepthStencilState(&description, Some(&mut depth_state)))?;
        // The plumes: tested against the lander's depth, so the hull hides
        // what is behind it, but not written to it; and added to the
        // picture's colour, leaving its coverage as it is (light, not a
        // surface: over the map they add their glow to the ground).
        let description = D3D11_DEPTH_STENCIL_DESC { DepthEnable: true.into(), DepthWriteMask: D3D11_DEPTH_WRITE_MASK_ZERO, DepthFunc: D3D11_COMPARISON_LESS, ..Default::default() };
        let mut plume_depth = None;
        failed("setting the plumes' depth test", device.CreateDepthStencilState(&description, Some(&mut plume_depth)))?;
        let mut description = D3D11_BLEND_DESC::default();
        description.RenderTarget[0] = D3D11_RENDER_TARGET_BLEND_DESC {
            BlendEnable: true.into(),
            SrcBlend: D3D11_BLEND_ONE,
            DestBlend: D3D11_BLEND_ONE,
            BlendOp: D3D11_BLEND_OP_ADD,
            SrcBlendAlpha: D3D11_BLEND_ZERO,
            DestBlendAlpha: D3D11_BLEND_ONE,
            BlendOpAlpha: D3D11_BLEND_OP_ADD,
            RenderTargetWriteMask: D3D11_COLOR_WRITE_ENABLE_ALL.0 as u8,
        };
        let mut plume_blend = None;
        failed("setting how the plumes add their light", device.CreateBlendState(&description, Some(&mut plume_blend)))?;

        let description = D3D11_BUFFER_DESC {
            ByteWidth: std::mem::size_of::<LiveFrame>() as u32,
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32,
            ..Default::default()
        };
        let mut frame = None;
        failed("making room for the lander's numbers", device.CreateBuffer(&description, None, Some(&mut frame)))?;

        Ok(Live {
            vertex: vertex.ok_or("no lander vertex shader")?,
            pixel: pixel.ok_or("no lander pixel shader")?,
            layout: layout.ok_or("no lander vertex layout")?,
            vertices,
            indices,
            index_count: mesh.indices.len() as u32,
            texture,
            picture,
            picture_target: picture_target.ok_or("no lander target")?,
            picture_read: picture_read.ok_or("no lander picture view")?,
            depth: depth.ok_or("no lander depth view")?,
            raster: raster.ok_or("no lander raster state")?,
            depth_state: depth_state.ok_or("no lander depth state")?,
            frame: frame.ok_or("no lander frame buffer")?,
            clip: mesh.clip,
            toward_sun: mesh.toward_sun,
            pod_vertex: pod_vertex.ok_or("no pod vertex shader")?,
            pod_pixel: pod_pixel.ok_or("no pod pixel shader")?,
            plume_vertex: plume_vertex.ok_or("no plume vertex shader")?,
            plume_pixel: plume_pixel.ok_or("no plume pixel shader")?,
            plume_depth: plume_depth.ok_or("no plume depth state")?,
            plume_blend: plume_blend.ok_or("no plume blend state")?,
        })
    }

    /// Draw the model at `pose`'s attitude (as much of it as `gate`
    /// allows, see `turn_allowed`) into its picture, with its thruster pods
    /// and whatever plumes are firing, then make the picture's mipmaps.
    /// Leaves the pipeline as the main pass expects it.
    unsafe fn draw(&self, context: &ID3D11DeviceContext, sampler: &ID3D11SamplerState, pose: &Pose, gate: f32) {
        let m = attitude_matrix(pose.attitude.map(|a| a * gate));
        let levels = jets(pose, gate);
        let all = nozzles();
        let pods = pods();
        let frame = LiveFrame {
            clip: self.clip,
            toward_sun: [self.toward_sun[0], self.toward_sun[1], self.toward_sun[2], 0.0],
            turn: std::array::from_fn(|r| [m[r][0], m[r][1], m[r][2], 0.0]),
            // A clock for the plumes' flicker only: nothing else depends on it.
            zoom: [LIVE_ZOOM, CLOCK.get_or_init(std::time::Instant::now).elapsed().as_secs_f32() % 1000.0, pose.engine_heat, 0.0],
            pods: std::array::from_fn(|q| [pods[q].0[0], pods[q].0[1], pods[q].0[2], 0.0]),
            jet_at: std::array::from_fn(|i| if i < NOZZLES { [all[i].at[0], all[i].at[1], all[i].at[2], levels[i]] } else { let e = ENGINES[i - NOZZLES]; [e[0], e[1], e[2], pose.engine] }),
            jet_out: std::array::from_fn(|i| if i < NOZZLES { [all[i].out[0], all[i].out[1], all[i].out[2], i as f32 * 1.618] } else { [0.0, 0.0, -1.0, 0.0] }),
            // The four engines fire together, so share one exhaust history.
            jet_puff: std::array::from_fn(|i| { let p = pose.puffs[i.min(NOZZLES)]; [p[0], p[1], 0.0, 0.0] }),
        };
        context.UpdateSubresource(&self.frame, 0, None, &frame as *const LiveFrame as *const c_void, 0, 0);
        context.OMSetRenderTargets(Some(&[Some(self.picture_target.clone())]), &self.depth);
        context.ClearRenderTargetView(&self.picture_target, &[0.0, 0.0, 0.0, 0.0]);
        context.ClearDepthStencilView(&self.depth, D3D11_CLEAR_DEPTH.0 as u32, 1.0, 0);
        context.RSSetViewports(Some(&[D3D11_VIEWPORT { TopLeftX: 0.0, TopLeftY: 0.0, Width: LIVE_SIZE as f32, Height: LIVE_SIZE as f32, MinDepth: 0.0, MaxDepth: 1.0 }]));
        context.RSSetState(&self.raster);
        context.OMSetDepthStencilState(&self.depth_state, 0);
        context.IASetInputLayout(&self.layout);
        let stride = 32u32;
        let offset = 0u32;
        context.IASetVertexBuffers(0, 1, Some(&Some(self.vertices.clone())), Some(&stride), Some(&offset));
        context.IASetIndexBuffer(&self.indices, DXGI_FORMAT_R32_UINT, 0);
        context.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
        context.VSSetShader(&self.vertex, None);
        context.VSSetConstantBuffers(1, Some(&[Some(self.frame.clone())]));
        context.PSSetShader(&self.pixel, None);
        context.PSSetConstantBuffers(1, Some(&[Some(self.frame.clone())]));
        context.PSSetShaderResources(6, Some(&[Some(self.texture.clone())]));
        context.PSSetSamplers(0, Some(&[Some(sampler.clone())]));
        context.DrawIndexed(self.index_count, 0, 0);

        // The pods: a small box each, 36 corners, made in the shader.
        context.IASetInputLayout(None);
        context.VSSetShader(&self.pod_vertex, None);
        context.PSSetShader(&self.pod_pixel, None);
        context.Draw(36 * 4, 0);
        // The plumes, if any fire: one quad each, 6 corners.
        if levels.iter().any(|&l| l > 0.0) || pose.puffs.iter().any(|p| p[0] > 0.0) {
            context.OMSetDepthStencilState(&self.plume_depth, 0);
            context.OMSetBlendState(&self.plume_blend, None, 0xFFFF_FFFF);
            context.VSSetShader(&self.plume_vertex, None);
            context.PSSetShader(&self.plume_pixel, None);
            context.Draw(6 * JETS as u32, 0);
            context.OMSetBlendState(None, None, 0xFFFF_FFFF);
        }

        // Back to how the main pass draws: no depth, default rasterizer, no
        // vertex buffer; and the picture free to be read.
        context.OMSetRenderTargets(None, None);
        context.RSSetState(None);
        context.OMSetDepthStencilState(None, 0);
        context.IASetInputLayout(None);
        context.GenerateMips(&self.picture_read);
        let _ = &self.picture;
    }
}