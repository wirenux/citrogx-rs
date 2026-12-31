use citrogx::{Engine, Vertex};

fn main() {
    unsafe {
        // gfxInit(GSP_BGR8_OES, GSP_RGB565_OES, false)
        ctru_sys::gfxInit(ctru_sys::GSP_BGR8_OES, ctru_sys::GSP_RGB565_OES, false);
        ctru_sys::consoleInit(ctru_sys::GFX_BOTTOM, core::ptr::null_mut());
        println!(
            "\x1b[2;2HCitroGX Engine 1.0\x1b[4;2HVertex colors\x1b[7;2HA      Pause or resume\x1b[9;2HSTART  Exit"
        );
    }
    let Some(mut engine) = Engine::start() else {
        println!("\x1b[12;2HRenderer startup failed.");
        return;
    };

    let mut angle = 0.0f32;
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

        let next = engine.refreshes() + 1;
        let ok = engine.step(1, |s| {
            s.setup_flat_screen(0x101526ff);
            s.triangles(3, |v| {
                for i in 0..3 {
                    let a = angle + i as f32 * 2.0943951;
                    v[i] = Vertex {
                        x: 0.48 * a.sin(),
                        y: 0.80 * a.cos(),
                        z: -0.5,
                        color: [32, 32, 32, 255],
                    };
                    v[i].color[i] = 255;
                }
            })
        });
        if !ok {
            break;
        }
        if !paused {
            angle = (angle + 0.012) % 6.2831853;
        }
        engine.wait_refresh(next);
    }
    drop(engine);
    unsafe { ctru_sys::gfxExit() };
}
