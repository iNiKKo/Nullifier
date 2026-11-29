//! A small always-on-top overlay for the game: frame rate and frame time,
//! the GPU/copy/texture split, draws, VRAM and RAM, CPU cores and a simple
//! frame-time graph. It is a Win32 layered window, so it is the same thing on
//! Windows and under Wine (where the launcher's MangoHud layer is optional).
//!
//! `VICTORY_OVERLAY=1` turns it on; F10 shows or hides it. The window is
//! click-through and never takes focus.

#![cfg(windows)]

use std::sync::{Mutex, OnceLock};

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, CreateFontW, CreatePen, CreateSolidBrush, DeleteObject, EndPaint, FillRect,
    LineTo, MoveToEx, SelectObject, SetBkMode, SetTextColor, TextOutW, CLEARTYPE_QUALITY,
    CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET, DEFAULT_PITCH, FW_NORMAL, HDC, HGDIOBJ, OUT_DEFAULT_PRECIS,
    PAINTSTRUCT, PS_SOLID, TRANSPARENT,
};
use windows::Win32::System::ProcessStatus::{GetPerformanceInfo, PERFORMANCE_INFORMATION};
use windows::Win32::System::SystemInformation::{
    GetPhysicallyInstalledSystemMemory, GetSystemInfo, GlobalMemoryStatusEx, MEMORYSTATUSEX,
    SYSTEM_INFO,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_F10};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetClientRect, GetMessageW, RegisterClassW,
    SetLayeredWindowAttributes, SetTimer, ShowWindow, TranslateMessage, MSG, SW_HIDE, SW_SHOWNOACTIVATE,
    WM_PAINT, WM_TIMER, WNDCLASSW, WS_EX_LAYERED,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};

/// The values the engine publishes for the overlay.
#[derive(Clone, Copy, Default)]
pub struct Stats {
    pub fps: f32,
    pub ms: f32,
    pub gpu_ms: f32,
    pub copy_ms: f32,
    pub texture_ms: f32,
    pub draws: u32,
    pub copy_mb: f32,
    pub texture_mb: f32,
}

static STATS: OnceLock<Mutex<Stats>> = OnceLock::new();
static HISTORY: OnceLock<Mutex<Vec<f32>>> = OnceLock::new();
static VRAM: OnceLock<Mutex<(u64, u64)>> = OnceLock::new();
static GPU: OnceLock<String> = OnceLock::new();
static CORES: OnceLock<u32> = OnceLock::new();
static STARTED: std::sync::Once = std::sync::Once::new();

fn stats() -> &'static Mutex<Stats> {
    STATS.get_or_init(|| Mutex::new(Stats::default()))
}
fn history() -> &'static Mutex<Vec<f32>> {
    HISTORY.get_or_init(|| Mutex::new(Vec::new()))
}
fn vram() -> &'static Mutex<(u64, u64)> {
    VRAM.get_or_init(|| Mutex::new((0, 0)))
}

/// Publishes one frame's numbers and starts the window on first use.
pub fn update(next: Stats) {
    if std::env::var_os("VICTORY_OVERLAY").is_none_or(|v| v != "1") {
        return;
    }
    *stats().lock().unwrap_or_else(|e| e.into_inner()) = next;
    let mut h = history().lock().unwrap_or_else(|e| e.into_inner());
    h.push(next.ms);
    if h.len() > 240 {
        h.remove(0);
    }
    STARTED.call_once(|| {
        let _ = std::thread::Builder::new()
            .name("victory-overlay".into())
            .spawn(run);
    });
}

fn query_system() {
    let mut info = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    // SAFETY: a plain out structure.
    unsafe { let _ = GlobalMemoryStatusEx(&mut info); }
    let (mut total, mut free) = (info.ullTotalPhys, info.ullAvailPhys);
    if total == 0 {
        // Wine can return zeros from GlobalMemoryStatusEx; the kernel's
        // performance counters and the installed-memory query are fallbacks.
        let mut perf = PERFORMANCE_INFORMATION {
            cb: size_of::<PERFORMANCE_INFORMATION>() as u32,
            ..Default::default()
        };
        // SAFETY: a plain out structure of the size it says.
        if unsafe {
            GetPerformanceInfo(&mut perf, size_of::<PERFORMANCE_INFORMATION>() as u32)
        }
        .is_ok()
        {
            total = perf.PhysicalTotal as u64 * perf.PageSize as u64;
            free = perf.PhysicalAvailable as u64 * perf.PageSize as u64;
        }
    }
    if total == 0 {
        let mut kb = 0u64;
        // SAFETY: a plain out value.
        if unsafe { GetPhysicallyInstalledSystemMemory(&mut kb) }.is_ok() {
            total = kb * 1024;
        }
    }
    if let Some(m) = VRAM.get() {
        *m.lock().unwrap_or_else(|e| e.into_inner()) = (total, free);
    }
    let mut sys = SYSTEM_INFO::default();
    // SAFETY: a plain out structure.
    unsafe { GetSystemInfo(&mut sys); }
    let _ = CORES.set(sys.dwNumberOfProcessors);
}

fn query_vram() {
    use windows::core::Interface;
    use windows::Win32::Graphics::Dxgi::{
        CreateDXGIFactory1, IDXGIFactory1, IDXGIAdapter3, DXGI_MEMORY_SEGMENT_GROUP_LOCAL,
        DXGI_QUERY_VIDEO_MEMORY_INFO,
    };
    // SAFETY: plain DXGI calls; failures leave the previous values.
    unsafe {
        let Ok(factory) = CreateDXGIFactory1::<IDXGIFactory1>() else { return };
        let Ok(adapter) = factory.EnumAdapters1(0) else { return };
        if GPU.get().is_none()
            && let Ok(desc) = adapter.GetDesc()
        {
            let len = desc.Description.iter().position(|&c| c == 0).unwrap_or(128);
            let _ = GPU.set(String::from_utf16_lossy(&desc.Description[..len]));
        }
        let Ok(adapter) = adapter.cast::<IDXGIAdapter3>() else { return };
        let mut info = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
        if adapter
            .QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, &mut info)
            .is_ok()
        {
            // The overlay's VRAM mutex also holds system RAM; keep the two
            // pairs apart by a second mutex would be overkill. Store VRAM in
            // the high half of a second tuple via a separate static below.
            *VRAM_USED.lock().unwrap_or_else(|e| e.into_inner()) = info.CurrentUsage;
            *VRAM_BUDGET.lock().unwrap_or_else(|e| e.into_inner()) = info.Budget;
        }
    }
}

static VRAM_USED: Mutex<u64> = Mutex::new(0);
static VRAM_BUDGET: Mutex<u64> = Mutex::new(0);

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

fn draw(hwnd: HWND) {
    let s = *stats().lock().unwrap_or_else(|e| e.into_inner());
    let (used, budget) = (
        *VRAM_USED.lock().unwrap_or_else(|e| e.into_inner()),
        *VRAM_BUDGET.lock().unwrap_or_else(|e| e.into_inner()),
    );
    let (ram_total, ram_free) = *vram().lock().unwrap_or_else(|e| e.into_inner());
    let cores = CORES.get().copied().unwrap_or(0);
    let mut ps = PAINTSTRUCT::default();
    // SAFETY: our window's paint.
    unsafe {
        let hdc: HDC = BeginPaint(hwnd, &mut ps);
        let mut rect = RECT::default();
        let _ = GetClientRect(hwnd, &mut rect);
        let bg = CreateSolidBrush(COLORREF(0x001e2129));
        FillRect(hdc, &rect, bg);
        let _ = DeleteObject(HGDIOBJ(bg.0));
        let _ = SetBkMode(hdc, TRANSPARENT);
        let font = CreateFontW(
            16,
            0,
            0,
            0,
            FW_NORMAL.0 as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            CLEARTYPE_QUALITY,
            DEFAULT_PITCH.0 as u32,
            w!("Consolas"),
        );
        let old = SelectObject(hdc, HGDIOBJ(font.0));
        let _ = SetTextColor(hdc, COLORREF(0x00e6e9f0));
        let mut lines = vec![
            format!("{}  |  {:.0} fps  {:.1} ms", GPU.get().map(String::as_str).unwrap_or("GPU"), s.fps, s.ms),
            format!("GPU {:.1} ms   copies {:.1} ms   textures {:.1} ms", s.gpu_ms, s.copy_ms, s.texture_ms),
            format!("{} draws   copy {:.0} MB   tex {:.0} MB", s.draws, s.copy_mb, s.texture_mb),
            if ram_total > 0 {
                format!(
                    "VRAM {:.1}/{:.1} GB   RAM {:.1}/{:.1} GB   {} cores",
                    used as f64 / 1e9,
                    budget as f64 / 1e9,
                    (ram_total.saturating_sub(ram_free)) as f64 / 1e9,
                    ram_total as f64 / 1e9,
                    cores
                )
            } else {
                format!(
                    "VRAM {:.1}/{:.1} GB   RAM n/a   {} cores",
                    used as f64 / 1e9,
                    budget as f64 / 1e9,
                    cores
                )
            },
        ];
        let h = history().lock().unwrap_or_else(|e| e.into_inner());
        let mut sorted = h.clone();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let median = sorted.get(sorted.len() / 2).copied().unwrap_or(0.0);
        let stalls = h.iter().filter(|&&ms| ms > median * 2.0 && ms > 40.0).count();
        lines.push(format!("{stalls} stalls in {} frames (F10 hides)", h.len()));
        for (i, line) in lines.iter().enumerate() {
            let w = line.encode_utf16().collect::<Vec<_>>();
            let _ = TextOutW(hdc, 10, 8 + 19 * i as i32, &w);
        }
        // Frame-time graph across the bottom.
        let pen = CreatePen(PS_SOLID, 1, COLORREF(0x0057c785));
        let old_pen = SelectObject(hdc, HGDIOBJ(pen.0));
        let max = h.iter().copied().fold(40.0f32, f32::max);
        let base = rect.bottom - 12;
        for (i, &ms) in h.iter().enumerate() {
            let x = 10 + i as i32;
            let y = base - ((ms / max) * 52.0) as i32;
            if i == 0 {
                let _ = MoveToEx(hdc, x, y, None);
            } else {
                let _ = LineTo(hdc, x, y);
            }
        }
        let _ = SelectObject(hdc, old_pen);
        let _ = DeleteObject(HGDIOBJ(pen.0));
        let _ = SelectObject(hdc, old);
        let _ = DeleteObject(HGDIOBJ(font.0));
        let _ = EndPaint(hwnd, &ps);
    }
}

extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => {
            draw(hwnd);
            LRESULT(0)
        }
        WM_TIMER => {
            query_vram();
            // F10 toggles the overlay.
            // SAFETY: a key state query.
            if unsafe { GetAsyncKeyState(VK_F10.0 as i32) } as u16 & 1 != 0 {
                static VISIBLE: std::sync::atomic::AtomicBool =
                    std::sync::atomic::AtomicBool::new(true);
                let now = !VISIBLE.load(std::sync::atomic::Ordering::Relaxed);
                VISIBLE.store(now, std::sync::atomic::Ordering::Relaxed);
                // SAFETY: our window.
                unsafe { let _ = ShowWindow(hwnd, if now { SW_SHOWNOACTIVATE } else { SW_HIDE }); }
            }
            // SAFETY: our window.
            unsafe { let _ = windows::Win32::Graphics::Gdi::InvalidateRect(Some(hwnd), None, false); }
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

fn run() {
    query_system();
    let class = wide("NullifierOverlay");
    let title = wide("Nullifier overlay");
    let hinstance = unsafe { windows::Win32::System::LibraryLoader::GetModuleHandleW(None) }
        .map(|h| h.into())
        .unwrap_or_default();
    // SAFETY: a plain GDI brush for the class background.
    let background = unsafe { CreateSolidBrush(COLORREF(0x001e2129)) };
    let wc = WNDCLASSW {
        style: Default::default(),
        lpfnWndProc: Some(wndproc),
        cbClsExtra: 0,
        cbWndExtra: 0,
        hInstance: hinstance,
        hIcon: Default::default(),
        hCursor: Default::default(),
        hbrBackground: background,
        lpszMenuName: PCWSTR::null(),
        lpszClassName: PCWSTR(class.as_ptr()),
    };
    // SAFETY: a class description we own.
    unsafe { RegisterClassW(&wc); }
    let hwnd = unsafe {
        CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            PCWSTR(class.as_ptr()),
            PCWSTR(title.as_ptr()),
            WS_POPUP,
            18,
            18,
            430,
            190,
            None,
            None,
            Some(hinstance),
            None,
        )
    };
    let Ok(hwnd) = hwnd else { return };
    // SAFETY: our window.
    unsafe {
        let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), 215, windows::Win32::UI::WindowsAndMessaging::LWA_ALPHA);
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        let _ = SetTimer(Some(hwnd), 1, 250, None);
    }
    let mut msg = MSG::default();
    // SAFETY: the thread's message loop.
    while unsafe { GetMessageW(&mut msg, None, 0, 0) }.as_bool() {
        unsafe {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
