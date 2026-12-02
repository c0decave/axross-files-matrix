//! The eyes' guard's measure on the GPU (measure.wgsl): both eyes' pictures
//! as shown, each on the head's angular grid, into one buffer; copied to a
//! small ring of buffers the CPU reads a frame or two later, each with the
//! head's turn, the time and the motion of the frame it measured.

use super::angular::{EyeView, HeadGrid};
use super::guard::{EyeCells, TAPS};
use super::pose::Quat;
use eframe::wgpu;
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

const FREE: u8 = 0;
const COPIED: u8 = 1;
const MAPPING: u8 = 2;
const MAPPED: u8 = 3;
const RING: usize = 3;

/// What a measured frame was: the head's turn in the world, the time since
/// the frame measured before it, whether the view travelled.
#[derive(Clone, Copy, Debug)]
pub struct Meta {
    pub head: Quat,
    pub dt: f32,
    pub moving: bool,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
struct Params {
    grid: [f32; 4],
    tan: [f32; 4],
    q: [f32; 4],
    dims: [u32; 4],
}

struct Slot {
    buffer: wgpu::Buffer,
    state: Arc<AtomicU8>,
    meta: Option<Meta>,
    /// The order it was measured in.
    seq: u64,
}

pub struct GpuMeasure {
    pub head: HeadGrid,
    pipeline: wgpu::ComputePipeline,
    layout: wgpu::BindGroupLayout,
    params: [wgpu::Buffer; 2],
    out: wgpu::Buffer,
    ring: Vec<Slot>,
    size: u64,
    seq: u64,
}

impl GpuMeasure {
    pub fn new(device: &wgpu::Device, head: HeadGrid) -> GpuMeasure {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("afm vr measure"),
            source: wgpu::ShaderSource::Wgsl(include_str!("measure.wgsl").into()),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("afm vr measure"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: false },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });
        let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("afm vr measure"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("afm vr measure"),
            layout: Some(&pl),
            module: &module,
            entry_point: Some("measure"),
            compilation_options: Default::default(),
            cache: None,
        });
        let params = [0, 1].map(|_| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("afm vr measure params"),
                size: std::mem::size_of::<Params>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        });
        // (both eyes, two vec4 a cell)
        let size = (2 * head.n() * 2 * 16) as u64;
        let out = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("afm vr measure out"),
            size,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        let ring = (0..RING)
            .map(|_| Slot {
                buffer: device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("afm vr measure read"),
                    size,
                    usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                }),
                state: Arc::new(AtomicU8::new(FREE)),
                meta: None,
                seq: 0,
            })
            .collect();
        GpuMeasure {
            head,
            pipeline,
            layout,
            params,
            out,
            ring,
            size,
            seq: 0,
        }
    }

    /// Measures eye `k` (0 left, 1 right) of this frame from `shown` (its
    /// picture as shown, before the veil).
    pub fn encode(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        k: usize,
        eye: &EyeView,
        shown: &wgpu::TextureView,
    ) {
        let h = &self.head;
        let [l, r, u, d] = eye.fov.tangents();
        let q = eye.in_head;
        let params = Params {
            grid: [h.ax0, h.ay0, h.cell, TAPS as f32],
            tan: [l, r, u, d],
            q: [q.x, q.y, q.z, q.w],
            dims: [h.w as u32, h.h as u32, (k * h.n()) as u32, 0],
        };
        queue.write_buffer(&self.params[k], 0, bytemuck::bytes_of(&params));
        let bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("afm vr measure"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.params[k].as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(shown),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: self.out.as_entire_binding(),
                },
            ],
        });
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("afm vr measure"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &bg, &[]);
        pass.dispatch_workgroups((h.w as u32).div_ceil(8), (h.h as u32).div_ceil(8), 1);
    }

    /// After both eyes: the measure copied for the CPU with what the frame
    /// was (false: no buffer free - the frame is not measured, the veil
    /// stays as it is; the next frame's `dt` takes this one's time).
    pub fn finish(&mut self, encoder: &mut wgpu::CommandEncoder, meta: Meta) -> bool {
        let Some(slot) = self
            .ring
            .iter_mut()
            .find(|s| s.state.load(Ordering::Acquire) == FREE)
        else {
            return false;
        };
        encoder.copy_buffer_to_buffer(&self.out, 0, &slot.buffer, 0, self.size);
        self.seq += 1;
        slot.seq = self.seq;
        slot.meta = Some(meta);
        slot.state.store(COPIED, Ordering::Release);
        true
    }

    /// After the frame's commands were submitted: the copies asked to be
    /// read, and every measure that is there read, the oldest first (with
    /// `wait`: the GPU waited for - the tests: a measure exactly a frame
    /// late).
    pub fn read(&mut self, device: &wgpu::Device, wait: bool) -> Vec<(Meta, [EyeCells; 2])> {
        for s in &self.ring {
            if s.state.load(Ordering::Acquire) == COPIED {
                s.state.store(MAPPING, Ordering::Release);
                let flag = s.state.clone();
                s.buffer.map_async(wgpu::MapMode::Read, .., move |r| {
                    flag.store(if r.is_ok() { MAPPED } else { FREE }, Ordering::Release);
                });
            }
        }
        let _ = device.poll(if wait {
            wgpu::PollType::wait_indefinitely()
        } else {
            wgpu::PollType::Poll
        });
        let mut ready: Vec<usize> = (0..self.ring.len())
            .filter(|&k| self.ring[k].state.load(Ordering::Acquire) == MAPPED)
            .collect();
        ready.sort_by_key(|&k| self.ring[k].seq);
        ready.into_iter().filter_map(|k| self.take(k)).collect()
    }

    /// A mapped slot's measure, the slot freed.
    fn take(&mut self, k: usize) -> Option<(Meta, [EyeCells; 2])> {
        let n = self.head.n();
        let slot = &mut self.ring[k];
        let mut cells = [EyeCells::blank(n), EyeCells::blank(n)];
        if let Ok(data) = slot.buffer.get_mapped_range(..) {
            let f: &[f32] = bytemuck::cast_slice(&data);
            for (k, c) in cells.iter_mut().enumerate() {
                for i in 0..n {
                    let o = (k * n + i) * 8;
                    if o + 4 < f.len() {
                        c.lum[i] = f[o];
                        c.red[i] = f[o + 1];
                        c.top[i] = f[o + 2];
                        c.bottom[i] = f[o + 3];
                        c.seen[i] = f[o + 4];
                    }
                }
            }
        }
        slot.buffer.unmap();
        slot.state.store(FREE, Ordering::Release);
        let meta = slot.meta.take()?;
        Some((meta, cells))
    }
}
