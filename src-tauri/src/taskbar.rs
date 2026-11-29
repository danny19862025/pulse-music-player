//! Windows taskbar thumbnail buttons (⏮ ⏯ ⏭ under the window preview), via the
//! official ITaskbarList3 API. Clicks are forwarded to the UI, which sends them
//! to whichever source is active. Icons are drawn in code (no icon files).

#[cfg(windows)]
mod imp {
    use std::cell::RefCell;
    use std::sync::OnceLock;

    use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
    use windows::Win32::Graphics::Gdi::{CreateBitmap, DeleteObject};
    use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
    use windows::Win32::UI::Shell::{
        DefSubclassProc, ITaskbarList3, SetWindowSubclass, THB_FLAGS, THB_ICON, THB_TOOLTIP, THBF_ENABLED,
        THBN_CLICKED, THUMBBUTTON, TaskbarList,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateIconIndirect, HICON, ICONINFO, RegisterWindowMessageW, WM_COMMAND,
    };
    use windows::core::w;

    pub const PREVIOUS: u32 = 1;
    pub const PLAY_PAUSE: u32 = 2;
    pub const NEXT: u32 = 3;

    static ON_CLICK: OnceLock<Box<dyn Fn(u32) + Send + Sync>> = OnceLock::new();
    static TASKBAR_CREATED: OnceLock<u32> = OnceLock::new();

    struct Icons {
        prev: HICON,
        play: HICON,
        pause: HICON,
        next: HICON,
    }

    thread_local! {
        // The window's UI thread only: COM taskbar object + icons + state.
        static STATE: RefCell<Option<(ITaskbarList3, Icons, bool)>> = const { RefCell::new(None) };
    }

    /// Install on the window's UI thread (call via run_on_main_thread).
    pub fn install(hwnd: HWND, on_click: impl Fn(u32) + Send + Sync + 'static) {
        let _ = ON_CLICK.set(Box::new(on_click));
        let msg = *TASKBAR_CREATED.get_or_init(|| unsafe { RegisterWindowMessageW(w!("TaskbarButtonCreated")) });
        let _ = msg;
        unsafe {
            let _ = SetWindowSubclass(hwnd, Some(subclass), 0x5245_534F, 0);
        }
        // The taskbar button usually exists already (the window was shown before setup ran).
        add_buttons(hwnd);
    }

    fn icons() -> Icons {
        Icons { prev: draw(Glyph::Prev), play: draw(Glyph::Play), pause: draw(Glyph::Pause), next: draw(Glyph::Next) }
    }

    fn tip(s: &str) -> [u16; 260] {
        let mut t = [0u16; 260];
        for (i, c) in s.encode_utf16().take(259).enumerate() {
            t[i] = c;
        }
        t
    }

    fn buttons(i: &Icons, playing: bool) -> [THUMBBUTTON; 3] {
        let b = |id, icon, t: &str| THUMBBUTTON {
            dwMask: THB_ICON | THB_TOOLTIP | THB_FLAGS,
            iId: id,
            hIcon: icon,
            szTip: tip(t),
            dwFlags: THBF_ENABLED,
            ..Default::default()
        };
        [
            b(PREVIOUS, i.prev, "Previous"),
            if playing { b(PLAY_PAUSE, i.pause, "Pause") } else { b(PLAY_PAUSE, i.play, "Play") },
            b(NEXT, i.next, "Next"),
        ]
    }

    fn add_buttons(hwnd: HWND) {
        let Ok(list) = (unsafe { CoCreateInstance::<_, ITaskbarList3>(&TaskbarList, None, CLSCTX_INPROC_SERVER) })
        else {
            return;
        };
        if unsafe { list.HrInit() }.is_err() {
            return;
        }
        let icons = icons();
        let playing = STATE.with(|s| s.borrow().as_ref().is_some_and(|(_, _, p)| *p));
        let bs = buttons(&icons, playing);
        // Adding twice fails (buttons can only be added once per taskbar button); update instead.
        if unsafe { list.ThumbBarAddButtons(hwnd, &bs) }.is_err() {
            let _ = unsafe { list.ThumbBarUpdateButtons(hwnd, &bs) };
        }
        STATE.with(|s| *s.borrow_mut() = Some((list, icons, playing)));
    }

    /// Switch the middle button between Play and Pause (UI thread).
    pub fn set_playing(hwnd: HWND, playing: bool) {
        STATE.with(|s| {
            if let Some((list, icons, p)) = s.borrow_mut().as_mut()
                && *p != playing
            {
                *p = playing;
                let _ = unsafe { list.ThumbBarUpdateButtons(hwnd, &buttons(icons, playing)) };
            }
        });
    }

    unsafe extern "system" fn subclass(
        hwnd: HWND,
        msg: u32,
        wp: WPARAM,
        lp: LPARAM,
        _id: usize,
        _data: usize,
    ) -> LRESULT {
        if Some(&msg) == TASKBAR_CREATED.get() {
            add_buttons(hwnd); // Explorer (re)created our taskbar button
        } else if msg == WM_COMMAND && ((wp.0 >> 16) & 0xffff) as u32 == THBN_CLICKED {
            if let Some(f) = ON_CLICK.get() {
                f((wp.0 & 0xffff) as u32);
            }
            return LRESULT(0);
        }
        unsafe { DefSubclassProc(hwnd, msg, wp, lp) }
    }

    // ───────────── icons drawn in code ─────────────

    #[derive(Clone, Copy)]
    enum Glyph {
        Prev,
        Play,
        Pause,
        Next,
    }

    const N: usize = 32;

    /// Is the point (x, y) in 0..1 inside the glyph?
    fn inside(g: Glyph, x: f32, y: f32) -> bool {
        let tri_right = |x0: f32, x1: f32| x >= x0 && x <= x1 && (y - 0.5).abs() <= 0.36 * (x1 - x) / (x1 - x0);
        let tri_left = |x0: f32, x1: f32| x >= x0 && x <= x1 && (y - 0.5).abs() <= 0.36 * (x - x0) / (x1 - x0);
        let bar = |x0: f32, x1: f32| x >= x0 && x <= x1 && (0.14..=0.86).contains(&y);
        match g {
            Glyph::Play => tri_right(0.26, 0.82),
            Glyph::Pause => bar(0.24, 0.42) || bar(0.58, 0.76),
            Glyph::Prev => bar(0.16, 0.28) || tri_left(0.30, 0.84),
            Glyph::Next => bar(0.72, 0.84) || tri_right(0.16, 0.70),
        }
    }

    /// Anti-aliased white glyph as a 32-bit icon (alpha from 4×4 supersampling).
    fn draw(g: Glyph) -> HICON {
        let mut px = vec![0u8; N * N * 4];
        for py in 0..N {
            for pxi in 0..N {
                let mut cov = 0;
                for sy in 0..4 {
                    for sx in 0..4 {
                        let x = (pxi as f32 + (sx as f32 + 0.5) / 4.0) / N as f32;
                        let y = (py as f32 + (sy as f32 + 0.5) / 4.0) / N as f32;
                        cov += inside(g, x, y) as u32;
                    }
                }
                let a = (cov * 255 / 16) as u8;
                let i = (py * N + pxi) * 4;
                px[i..i + 4].copy_from_slice(&[a, a, a, a]); // premultiplied white, BGRA
            }
        }
        unsafe {
            let color = CreateBitmap(N as i32, N as i32, 1, 32, Some(px.as_ptr().cast()));
            let mask = CreateBitmap(N as i32, N as i32, 1, 1, Some(vec![0u8; N * N / 8].as_ptr().cast()));
            let info = ICONINFO { fIcon: true.into(), xHotspot: 0, yHotspot: 0, hbmMask: mask, hbmColor: color };
            let icon = CreateIconIndirect(&info).unwrap_or_default();
            let _ = DeleteObject(color.into());
            let _ = DeleteObject(mask.into());
            icon
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn glyph_shapes_are_where_expected() {
            // Play: filled near the left-middle, empty at the top-left corner.
            assert!(inside(Glyph::Play, 0.35, 0.5));
            assert!(!inside(Glyph::Play, 0.1, 0.1));
            // Pause: two bars with a gap in the middle.
            assert!(inside(Glyph::Pause, 0.3, 0.5) && inside(Glyph::Pause, 0.7, 0.5));
            assert!(!inside(Glyph::Pause, 0.5, 0.5));
            // Prev/next are mirror images.
            assert!(inside(Glyph::Prev, 0.2, 0.5) && inside(Glyph::Next, 0.8, 0.5));
        }
    }
}

#[cfg(windows)]
pub use imp::{NEXT, PLAY_PAUSE, PREVIOUS, install, set_playing};
