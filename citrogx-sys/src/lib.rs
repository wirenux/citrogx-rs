#![allow(non_camel_case_types)]

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct CgxVertex {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub color: [u8; 4],
}

unsafe extern "C" {
    pub fn cgx_start() -> bool;
    pub fn cgx_stop();
    pub fn cgx_stopped() -> bool;
    pub fn cgx_refreshes() -> u32;
    pub fn cgx_wait_refresh(n: u32);
    pub fn cgx_begin_step(pictures: u32);
    pub fn cgx_end_step();
    pub fn cgx_setup_flat_screen(clear_rgba: u32);
    pub fn cgx_vertices(n: u32) -> *mut CgxVertex;
    pub fn cgx_draw_triangles(v: *mut CgxVertex, n: u32);
    pub fn cgx_shim_draw_cube(
        view: *const [f32; 4],
        projection: *const [f32; 4],
        clear_color: u32,
        before: *const [f32; 4],
        now: *const [f32; 4],
        tex_w: u32,
        tex_h: u32,
        tex_data: *const u8,
    ) -> bool;
}
