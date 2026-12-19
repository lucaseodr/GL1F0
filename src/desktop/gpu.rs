//! One D3D11 immediate context per render thread. Each display owns its grid and back buffers.
use crate::Frame;
use std::{
    cell::RefCell,
    rc::{Rc, Weak},
};
use windows::{
    Win32::{
        Foundation::{E_INVALIDARG, HMODULE, HWND},
        Graphics::{
            Direct3D::*,
            Direct3D11::*,
            DirectComposition::*,
            Dxgi::{Common::*, *},
        },
    },
    core::{Interface, Result},
};

struct Device {
    d3d: ID3D11Device,
    ctx: ID3D11DeviceContext,
    composition: IDCompositionDevice,
    factory: IDXGIFactory2,
}

impl Device {
    fn shared() -> Result<Rc<Self>> {
        thread_local! {
            static CURRENT: RefCell<Weak<Device>> = const { RefCell::new(Weak::new()) };
        }
        CURRENT.with(|slot| {
            if let Some(device) = slot.borrow().upgrade() {
                return Ok(device);
            }
            let device = Rc::new(Self::new()?);
            *slot.borrow_mut() = Rc::downgrade(&device);
            Ok(device)
        })
    }

    fn new() -> Result<Self> {
        // No software adapter. GDI is cheaper when hardware acceleration is unavailable.
        unsafe {
            let (mut d3d, mut ctx) = (None, None);
            D3D11CreateDevice(
                None,
                D3D_DRIVER_TYPE_HARDWARE,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                Some(&[D3D_FEATURE_LEVEL_11_0]),
                D3D11_SDK_VERSION,
                Some(&mut d3d),
                None,
                Some(&mut ctx),
            )?;
            let (d3d, ctx) = (d3d.unwrap(), ctx.unwrap());
            let dxgi: IDXGIDevice = d3d.cast()?;
            let factory = dxgi.GetAdapter()?.GetParent()?;
            let composition = DCompositionCreateDevice(&dxgi)?;
            let (mut vs, mut ps) = (None, None);
            d3d.CreateVertexShader(
                include_bytes!(concat!(env!("OUT_DIR"), "/grid.vs")),
                None,
                Some(&mut vs),
            )?;
            d3d.CreatePixelShader(
                include_bytes!(concat!(env!("OUT_DIR"), "/grid.ps")),
                None,
                Some(&mut ps),
            )?;
            ctx.VSSetShader(vs.as_ref(), None);
            ctx.PSSetShader(ps.as_ref(), None);
            ctx.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            Ok(Self {
                d3d,
                ctx,
                factory,
                composition,
            })
        }
    }

    fn target(&self, texture: &ID3D11Texture2D) -> Result<ID3D11RenderTargetView> {
        let mut view = None;
        unsafe {
            self.d3d
                .CreateRenderTargetView(texture, None, Some(&mut view))?;
        }
        Ok(view.unwrap())
    }
}

fn texture_desc(width: u32, height: u32, format: DXGI_FORMAT) -> D3D11_TEXTURE2D_DESC {
    D3D11_TEXTURE2D_DESC {
        Width: width,
        Height: height,
        Format: format,
        MipLevels: 1,
        ArraySize: 1,
        SampleDesc: DXGI_SAMPLE_DESC {
            Count: 1,
            Quality: 0,
        },
        BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
        ..Default::default()
    }
}

struct Grid {
    layout: [u32; 12],
    pitch: usize,
    texture: ID3D11Texture2D,
    views: [Option<ID3D11ShaderResourceView>; 2],
    constants: ID3D11Buffer,
    cols: u32,
    rows: u32,
}

impl Grid {
    fn new(device: &Device, frame: &Frame) -> Result<Self> {
        let (w, h) = (frame.font.w as u32, frame.font.h as u32);
        let (width, height) = (frame.width as u32, frame.height as u32);
        let (cols, rows) = (width / w, height / h);
        let layout = [
            (width % w) / 2,
            (height % h) / 2,
            w,
            h,
            (1.0 / w as f32).to_bits(),
            (1.0 / h as f32).to_bits(),
            cols * w,
            rows * h,
            frame.background,
            frame.glow,
            0,
            0,
        ];
        let masks = frame.font.mask(0);
        let (mut texture, mut atlas, mut buffer) = (None, None, None);
        let mut views = [None, None];
        let d = &device.d3d;
        // The atlas has 128 glyphs stacked vertically. Both initial data slices
        // stay alive until Create* has copied them into immutable resources.
        unsafe {
            d.CreateTexture2D(
                &texture_desc(cols, rows, DXGI_FORMAT_R32_UINT),
                None,
                Some(&mut texture),
            )?;
            let texture = texture.unwrap();
            let mut desc = texture_desc(w, 128 * h, DXGI_FORMAT_R32_UINT);
            desc.Usage = D3D11_USAGE_IMMUTABLE;
            d.CreateTexture2D(
                &desc,
                Some(&D3D11_SUBRESOURCE_DATA {
                    pSysMem: masks.as_ptr().cast(),
                    SysMemPitch: w * 4,
                    ..Default::default()
                }),
                Some(&mut atlas),
            )?;
            d.CreateShaderResourceView(&texture, None, Some(&mut views[0]))?;
            d.CreateShaderResourceView(&atlas.unwrap(), None, Some(&mut views[1]))?;
            d.CreateBuffer(
                &D3D11_BUFFER_DESC {
                    ByteWidth: size_of_val(&layout) as u32,
                    Usage: D3D11_USAGE_DEFAULT,
                    BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32,
                    ..Default::default()
                },
                Some(&D3D11_SUBRESOURCE_DATA {
                    pSysMem: layout.as_ptr().cast(),
                    ..Default::default()
                }),
                Some(&mut buffer),
            )?;
            Ok(Self {
                layout,
                pitch: frame.pitch(),
                texture,
                views,
                constants: buffer.unwrap(),
                cols,
                rows,
            })
        }
    }

    fn draw(
        &mut self,
        device: &Device,
        target: &ID3D11RenderTargetView,
        frame: &Frame,
    ) -> Result<()> {
        let cells = frame.grid.as_ref().ok_or(E_INVALIDARG)?;
        if cells.len() != self.cols as usize * self.rows as usize {
            return Err(E_INVALIDARG.into());
        }
        let c = &device.ctx;
        if (self.layout[8], self.layout[9]) != (frame.background, frame.glow) {
            self.layout[8] = frame.background;
            self.layout[9] = frame.glow;
            unsafe {
                c.UpdateSubresource(&self.constants, 0, None, self.layout.as_ptr().cast(), 0, 0);
            }
        }
        // R32_UINT has exactly one u32 per texel. UpdateSubresource consumes
        // the data before returning. The context never stores the Rust pointer.
        unsafe {
            c.UpdateSubresource(
                &self.texture,
                0,
                None,
                cells.as_ptr().cast(),
                self.cols * 4,
                0,
            );
            c.PSSetShaderResources(0, Some(&self.views));
            c.PSSetConstantBuffers(0, Some(&[Some(self.constants.clone())]));
            c.RSSetViewports(Some(&[D3D11_VIEWPORT {
                Width: frame.width as f32,
                Height: frame.height as f32,
                MaxDepth: 1.,
                ..Default::default()
            }]));
            c.OMSetRenderTargets(Some(&[Some(target.clone())]), None);
            c.Draw(3, 0);
            c.OMSetRenderTargets(None, None);
        }
        Ok(())
    }
}

// Keep the visual bound for the life of this surface. The weak device cache
// releases the driver when the last monitor is removed.
pub(super) struct Output {
    _target: IDCompositionTarget,
    view: ID3D11RenderTargetView,
    chain: IDXGISwapChain1,
    grid: Option<Grid>,
    device: Rc<Device>,
}

impl Output {
    pub(super) fn new(hwnd: super::HWND, width: i32, height: i32) -> Result<Self> {
        let device = Device::shared()?;
        unsafe {
            let chain = device.factory.CreateSwapChainForComposition(
                &device.d3d,
                &DXGI_SWAP_CHAIN_DESC1 {
                    Width: width as u32,
                    Height: height as u32,
                    Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    BufferCount: 2,
                    BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                    SampleDesc: DXGI_SAMPLE_DESC {
                        Count: 1,
                        Quality: 0,
                    },
                    SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
                    AlphaMode: DXGI_ALPHA_MODE_IGNORE,
                    Scaling: DXGI_SCALING_STRETCH,
                    ..Default::default()
                },
                None,
            )?;
            let view = device.target(&chain.GetBuffer(0)?)?;
            let comp = &device.composition;
            let target = comp.CreateTargetForHwnd(HWND(hwnd), true)?;
            let visual = comp.CreateVisual()?;
            visual.SetContent(&chain)?;
            target.SetRoot(&visual)?;
            comp.Commit()?;
            Ok(Self {
                _target: target,
                view,
                chain,
                grid: None,
                device,
            })
        }
    }

    pub(super) fn present(&mut self, frame: &Frame) -> Result<()> {
        if self
            .grid
            .as_ref()
            .is_none_or(|g| g.pitch != frame.pitch() || (g.layout[9] == 0) != (frame.glow == 0))
        {
            self.grid = Some(Grid::new(&self.device, frame)?);
        }
        self.grid
            .as_mut()
            .unwrap()
            .draw(&self.device, &self.view, frame)?;
        unsafe { self.chain.Present(0, DXGI_PRESENT(0)).ok() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenes::SCENES;

    #[test]
    #[ignore = "requires a Direct3D 11 hardware adapter"]
    fn gpu_matches_gdi_pixels() -> Result<()> {
        let d = Device::shared()?;
        for (w, h) in [(641, 363), (1920, 1080)] {
            let mut desc = texture_desc(w, h, DXGI_FORMAT_B8G8R8A8_UNORM);
            desc.BindFlags = D3D11_BIND_RENDER_TARGET.0 as u32;
            let (mut color, mut readback) = (None, None);
            unsafe {
                d.d3d.CreateTexture2D(&desc, None, Some(&mut color))?;
                desc.BindFlags = 0;
                desc.Usage = D3D11_USAGE_STAGING;
                desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
                d.d3d.CreateTexture2D(&desc, None, Some(&mut readback))?;
            }
            let (color, readback) = (color.unwrap(), readback.unwrap());
            let view = d.target(&color)?;
            for pitch in [6, 9, 12] {
                let mut expected = Frame::for_desktop(w as usize, h as usize, pitch);
                let mut frame = Frame::for_grid(w as usize, h as usize, pitch);
                for glow in [0, 65] {
                    expected.set_surface(crate::BLACK, glow);
                    frame.set_surface(crate::BLACK, glow);
                    let mut grid = Grid::new(&d, &frame)?;
                    for scene in SCENES {
                        for t in [0., 1. / 48., 0.47, 0.47, 12.31, 0.] {
                            if glow > 0 {
                                let (bg, amount) = if t > 0.1 {
                                    (0x41146a, 100)
                                } else {
                                    (0x082318, 35)
                                };
                                expected.set_surface(bg, amount);
                                frame.set_surface(bg, amount);
                            }
                            scene.render(&mut expected, t);
                            scene.render(&mut frame, t);
                            grid.draw(&d, &view, &frame)?;
                            unsafe {
                                d.ctx.CopyResource(&readback, &color);
                                let mut map = D3D11_MAPPED_SUBRESOURCE::default();
                                d.ctx.Map(&readback, 0, D3D11_MAP_READ, 0, Some(&mut map))?;
                                for (j, row) in
                                    expected.pixels().chunks_exact(w as usize).enumerate()
                                {
                                    let start =
                                        map.pData.cast::<u8>().add(j * map.RowPitch as usize);
                                    let got =
                                        std::slice::from_raw_parts(start.cast::<u32>(), w as usize);
                                    assert!(
                                        got.iter().zip(row).all(|(a, b)| a & 0xffffff == *b),
                                        "{scene:?} {w}x{h} pitch {pitch} t={t} row={j}"
                                    );
                                }
                                d.ctx.Unmap(&readback, 0);
                            }
                        }
                    }
                }
                frame.rasterize();
                assert_eq!(frame.pixels(), expected.pixels());
            }
        }
        Ok(())
    }
}
