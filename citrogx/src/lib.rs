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
    }
}

pub struct Step<'e> {
    _engine: PhantomData<&'e mut Engine>,
}

impl<'a> Step<'a> {
    pub fn setup_flat_screen(&mut self, clear_rgba: u32) {
        unsafe { sys::cgx_setup_flat_screen(clear_rgba) }
    }

    pub fn triangles(&mut self, n: u32, fill: impl FnOnce(&mut [Vertex])) {
        unsafe {
            let ptr = sys::cgx_vertices(n) as *mut Vertex;
            if !ptr.is_null() {
                let slice = core::slice::from_raw_parts_mut(ptr, n as usize);
                fill(slice);
                sys::cgx_draw_triangles(ptr as *mut sys::CgxVertex, n);
            }
        }
    }

    pub fn textured_cube(
        &mut self,
        view: &[[f32; 4]; 3],
        projection: &[[f32; 4]; 4],
        clear_color: u32,
        before: &[[f32; 4]; 3],
        now: &[[f32; 4]; 3],
        tex_w: u32,
        tex_h: u32,
        tex_data: &[u8],
    ) -> bool {
        debug_assert_eq!(tex_data.len(), (tex_w * tex_h) as usize);
        unsafe {
            sys::cgx_shim_draw_cube(
                view.as_ptr(),
                projection.as_ptr(),
                clear_color,
                before.as_ptr(),
                now.as_ptr(),
                tex_w,
                tex_h,
                tex_data.as_ptr(),
            )
        }
    }
}
