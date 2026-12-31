use citrogx::Engine;

const ASPECT: f32 = 400.0 / 240.0;
const NEAR_PLANE: f32 = 1.0;
const FAR_PLANE: f32 = 10.0;
const DEPTH_SCALE: f32 = NEAR_PLANE / (NEAR_PLANE - FAR_PLANE);

const VIEW: [[f32; 4]; 3] = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 0.8, -0.6, 0.0],
    [0.0, 0.6, 0.8, -5.0],
];

const PROJECTION: [[f32; 4]; 4] = [
    [2.0 / ASPECT, 0.0, 0.0, 0.0],
    [0.0, 2.0, 0.0, 0.0],
    [0.0, 0.0, DEPTH_SCALE, DEPTH_SCALE * FAR_PLANE],
    [0.0, 0.0, -1.0, 0.0],
];

fn rotate_y(angle: f32) -> [[f32; 4]; 3] {
    let (s, c) = angle.sin_cos();
    [[c, 0.0, s, 0.0], [0.0, 1.0, 0.0, 0.0], [-s, 0.0, c, 0.0]]
}

fn checker_8x8() -> [u8; 64] {
    let mut tex = [0u8; 64];
    for y in 0..8 {
        for x in 0..8 {
            tex[y * 8 + x] = if (x + y) % 2 == 1 { 255 } else { 96 };
        }
    }
    tex
}

fn main() {
    unsafe {
        ctru_sys::gfxInit(ctru_sys::GSP_BGR8_OES, ctru_sys::GSP_RGB565_OES, false);
        ctru_sys::consoleInit(ctru_sys::GFX_BOTTOM, core::ptr::null_mut());
        println!(
            "\x1b[2;2HCitroGX Engine 1.0\x1b[4;2HTextured cube\x1b[7;2HA      Pause or resume\x1b[9;2HSTART  Exit"
        );
    }

    let Some(mut engine) = Engine::start() else {
        println!("\x1b[12;2HRenderer startup failed.");
        unsafe { ctru_sys::gfxExit() };
        return;
    };

    let pictures = 2;
    let checker = checker_8x8();
    let mut angle = 0.6f32;
    let mut before = rotate_y(angle);
    let mut paused = false;

    while unsafe { ctru_sys::aptMainLoop() } && !engine.stopped() {
        let keys = unsafe {
            ctru_sys::hidScanInput();
            ctru_sys::hidKeysDown()
        };
        if keys & ctru_sys::KEY_START != 0 {
            break;
        }
        if keys & ctru_sys::KEY_A != 0 {
            paused = !paused;
        }

        let next = engine.refreshes() + pictures;
        let now = rotate_y(angle);

        let ok = engine.step(pictures, |s| {
            s.textured_cube(
                &VIEW,
                &PROJECTION,
                0x1015_26ff,
                &before,
                &now,
                8,
                8,
                &checker,
            )
        });
        if !ok {
            break;
        }

        if !paused {
            angle = (angle + 0.024) % core::f32::consts::TAU;
        }
        before = now;
        engine.wait_refresh(next);
    }

    drop(engine);
    unsafe { ctru_sys::gfxExit() };
}
