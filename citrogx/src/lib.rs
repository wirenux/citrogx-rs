use citrogx_sys as sys;
use std::marker::PhantomData;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vertex {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub color: [u8; 4],
}

// Il ne doit exister qu'un seul moteur, sur un seul thread.
pub struct Engine {
    _not_send_sync: PhantomData<*const ()>,
}

impl Engine {
    pub fn start() -> Option<Engine> {
        if unsafe { sys::cgx_start() } {
            Some(Engine {
                _not_send_sync: PhantomData,
            })
        } else {
            None
        }
    }
    pub fn stopped(&self) -> bool {
        unsafe { sys::cgx_stopped() }
    }
    pub fn refreshes(&self) -> u32 {
        unsafe { sys::cgx_refreshes() }
    }
    pub fn wait_refresh(&self, n: u32) {
        unsafe { sys::cgx_wait_refresh(n) }
    }

    /// begin_step, ta closure, puis end_step (même en cas d'early return).
    pub fn step<R>(&mut self, pictures: u32, f: impl FnOnce(&mut Step<'_>) -> R) -> R {
        unsafe { sys::cgx_begin_step(pictures) };
        let mut step = Step {
            _engine: PhantomData,
        };
        let r = f(&mut step);
        unsafe { sys::cgx_end_step() };
        r
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        unsafe { sys::cgx_stop() }
    } // plus de stop() oublié
}

pub struct Step<'e> {
    _engine: PhantomData<&'e mut Engine>,
}

impl Step<'_> {
    pub fn setup_flat_screen(&mut self, clear_rgba: u32) {
        unsafe { sys::cgx_setup_flat_screen(clear_rgba) }
    }

    /// Remplit `n` sommets dans la closure, puis dessine un triangle (n = 3).
    /// Les sommets n'existent que pendant la closure : impossible de les garder après le step.
    pub fn triangles(&mut self, n: usize, fill: impl FnOnce(&mut [Vertex])) -> bool {
        let p = unsafe { sys::cgx_vertices(n as u32) } as *mut Vertex;
        if p.is_null() {
            return false;
        }
        let slice = unsafe { std::slice::from_raw_parts_mut(p, n) };
        fill(slice);
        unsafe { sys::cgx_draw_triangles(p as *mut sys::CgxVertex, n as u32) };
        true
    }
}
