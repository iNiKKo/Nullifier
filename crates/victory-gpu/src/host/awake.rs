//! Keeps the card's clocks up between submissions (`VICTORY_CARD_AWAKE=1`; off
//! by default). The card stands idle part of every frame, many times for a
//! millisecond or two each, while the CPU prepares the next submission. The
//! driver takes that for a light load and lowers the clocks, and what comes
//! next starts slow: a captured frame whose lists take 30 ms sent in one go
//! takes 38-40 ms with waits of 1.2-2.4 ms between its submissions.
//!
//! One group of 64 threads counts on a compute queue, over and over: it takes
//! one or two of the card's few thousand wave slots, and the card is never
//! idle. Nothing is sent once no submission has gone out for a quarter of a
//! second (a title that stands still), nor while the frames are made of few
//! submissions ([`MANY`]): a menu's frame has no gaps between its submissions
//! to keep the clocks up through.
//!
//! Ported from `trustno1-coder/VIctory-NVIDIA` (`crates/victory-gpu/src/host/awake.rs`),
//! GPL-3.0-or-later, whose switch this is.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::time::Duration;

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject};
use windows::core::Interface;

/// About 2 ms at full clocks: 500 sends a second.
/// The root signature is made here (one unordered access view), as the
/// indirect-argument clamp's is: a shader's embedded one is not a serialized
/// root signature, and passing the shader blob to `CreateRootSignature`
/// failed with E_FAIL under Wine.
const COUNT: &str = r#"
RWByteAddressBuffer sum : register(u0);
[numthreads(64, 1, 1)]
void main(uint3 id : SV_DispatchThreadID) {
    uint x = id.x;
    [loop] for (uint i = 0; i < 400000u; i++) x = x * 1664525u + 1013904223u;
    sum.Store(id.x * 4u, x);
}
"#;

/// Quiet this long after the last submission.
const QUIET_MS: u64 = 250;

fn now_ms() -> u64 {
    static START: OnceLock<std::time::Instant> = OnceLock::new();
    START
        .get_or_init(std::time::Instant::now)
        .elapsed()
        .as_millis() as u64
}

/// When a submission was last sent ([`now_ms`] plus one; 0: never).
static LAST: AtomicU64 = AtomicU64::new(0);

/// The card is kept awake only after a frame of at least this many of the
/// title's submissions: what it is for is the gaps between some thirty of
/// them a frame, and a menu sends three.
const MANY: u32 = 8;

/// The title's submissions frame by frame (frames presented so far, from
/// `crate::queue::presented`): how many the last whole frame had.
struct PerFrame {
    frame: AtomicU64,
    so_far: AtomicU32,
    last: AtomicU32,
}

impl PerFrame {
    const fn new() -> PerFrame {
        PerFrame {
            frame: AtomicU64::new(0),
            so_far: AtomicU32::new(0),
            last: AtomicU32::new(0),
        }
    }

    /// One submission while `frame` frames have been presented.
    fn sent(&self, frame: u64) {
        if self.frame.swap(frame, Ordering::Relaxed) == frame {
            self.so_far.fetch_add(1, Ordering::Relaxed);
        } else {
            self.last
                .store(self.so_far.swap(1, Ordering::Relaxed), Ordering::Relaxed);
        }
    }

    /// The submissions of the last whole frame.
    fn last(&self) -> u32 {
        self.last.load(Ordering::Relaxed)
    }
}

static PER_FRAME: PerFrame = PerFrame::new();

fn wanted() -> bool {
    wanted_at(
        LAST.load(Ordering::Relaxed),
        now_ms(),
        PER_FRAME.last(),
        mode(),
    )
}

/// [`wanted`] at `now`, the last submission at `last` (plus one; 0: none yet),
/// after a frame of `per_frame` submissions.
fn wanted_at(last: u64, now: u64, per_frame: u32, mode: Mode) -> bool {
    last != 0
        && now + 1 < last + QUIET_MS
        && per_frame >= MANY
        && (mode != Mode::ByTurns || now / TURN_MS % 2 == 1)
}

/// With `VICTORY_CARD_AWAKE=turns`: this long on, this long off.
const TURN_MS: u64 = 20_000;

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Off,
    On,
    /// On and off by turns, to compare the two in one run (the log says when).
    ByTurns,
}

fn mode() -> Mode {
    fn of(value: Option<&str>) -> Mode {
        match value {
            Some("1") => Mode::On,
            Some("turns") => Mode::ByTurns,
            _ => Mode::Off,
        }
    }
    static MODE: OnceLock<Mode> = OnceLock::new();
    *MODE.get_or_init(|| of(std::env::var("VICTORY_CARD_AWAKE").ok().as_deref()))
}

/// A submission of the title's goes to `device`'s drawing queue.
pub(crate) fn sent(device: &ID3D12Device) {
    if mode() == Mode::Off {
        return;
    }
    let now = now_ms();
    PER_FRAME.sent(crate::queue::presented());
    let before = LAST.swap(now + 1, Ordering::Relaxed);
    if mode() == Mode::ByTurns && before.saturating_sub(1) / TURN_MS != now / TURN_MS {
        tracing::info!(
            on = now / TURN_MS % 2 == 1,
            "the card is kept awake, by turns"
        );
    }
    static STARTED: std::sync::Once = std::sync::Once::new();
    STARTED.call_once(|| {
        tracing::info!("the card is kept awake between submissions (VICTORY_CARD_AWAKE)");
        // Runs as long as the process does.
        start(device);
    });
}

/// Starts the thread that keeps the card busy while [`wanted`]; it ends with
/// the process.
fn start(device: &ID3D12Device) {
    let device = device.clone();
    let spawned = std::thread::Builder::new()
        .name("victory-card-awake".into())
        .spawn(move || {
            if let Err(e) = run(&device, &wanted) {
                tracing::warn!(error = %e, "the card is not kept awake");
            }
        });
    if let Err(e) = spawned {
        tracing::warn!(error = %e, "the card is not kept awake");
    }
}

fn run(device: &ID3D12Device, wanted: &dyn Fn() -> bool) -> windows::core::Result<()> {
    let code = super::compile(
        COUNT,
        windows::core::s!("main"),
        windows::core::s!("cs_5_1"),
    )?;
    let root = super::root_signature_from_params(
        device,
        &[super::root_param_descriptor(
            D3D12_ROOT_PARAMETER_TYPE_UAV,
            0,
        )],
    )?;
    // SAFETY: plain object creation; the code lives through the calls, and
    // the root signature outlives the lists. Two closed lists, sent in turn,
    // whose objects live until what was sent last has run.
    unsafe {
        let pso: ID3D12PipelineState =
            device.CreateComputePipelineState(&D3D12_COMPUTE_PIPELINE_STATE_DESC {
                pRootSignature: std::mem::transmute_copy(&root),
                CS: D3D12_SHADER_BYTECODE {
                    pShaderBytecode: code.as_ptr().cast(),
                    BytecodeLength: code.len(),
                },
                ..Default::default()
            })?;
        let queue: ID3D12CommandQueue = device.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC {
            Type: D3D12_COMMAND_LIST_TYPE_COMPUTE,
            ..Default::default()
        })?;
        let mut sum: Option<ID3D12Resource> = None;
        device.CreateCommittedResource(
            &D3D12_HEAP_PROPERTIES {
                Type: D3D12_HEAP_TYPE_DEFAULT,
                ..Default::default()
            },
            D3D12_HEAP_FLAG_NONE,
            &D3D12_RESOURCE_DESC {
                Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
                Width: 256,
                Height: 1,
                DepthOrArraySize: 1,
                MipLevels: 1,
                SampleDesc: windows::Win32::Graphics::Dxgi::Common::DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
                Flags: D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
                ..Default::default()
            },
            D3D12_RESOURCE_STATE_COMMON,
            None,
            &mut sum,
        )?;
        let sum = sum.ok_or_else(windows::core::Error::empty)?;
        let allocator: ID3D12CommandAllocator =
            device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_COMPUTE)?;
        let mut lists = Vec::new();
        for _ in 0..2 {
            let list: ID3D12GraphicsCommandList =
                device.CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_COMPUTE, &allocator, &pso)?;
            list.SetComputeRootSignature(&root);
            list.SetComputeRootUnorderedAccessView(0, sum.GetGPUVirtualAddress());
            list.Dispatch(1, 1, 1);
            list.Close()?;
            lists.push(Some(list.cast::<ID3D12CommandList>()?));
        }
        let fence: ID3D12Fence = device.CreateFence(0, D3D12_FENCE_FLAG_NONE)?;
        let event = CreateEventW(None, false, false, None)?;
        let mut value = 0u64;
        loop {
            if !wanted() {
                std::thread::sleep(Duration::from_millis(2));
                continue;
            }
            // Never more than two on the way.
            if value >= 2 && fence.GetCompletedValue() + 2 <= value {
                fence.SetEventOnCompletion(value - 1, event)?;
                WaitForSingleObject(event, 1000);
                device.GetDeviceRemovedReason()?;
                continue;
            }
            queue.ExecuteCommandLists(&lists[(value % 2) as usize..][..1]);
            value += 1;
            queue.Signal(&fence, value)?;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The title's submissions are counted frame by frame: a menu's three a
    /// frame leave the card alone, a frame of the game's thirty keeps it awake.
    #[test]
    fn submissions_are_counted_frame_by_frame() {
        let counts = PerFrame::new();
        assert_eq!(counts.last(), 0, "no whole frame yet");
        for _ in 0..3 {
            counts.sent(1);
        }
        assert_eq!(counts.last(), 0, "the first frame is not over");
        counts.sent(2);
        assert_eq!(counts.last(), 3);
        assert!(counts.last() < MANY, "a menu's frame");
        for _ in 0..29 {
            counts.sent(2);
        }
        counts.sent(3);
        assert_eq!(counts.last(), 30);
        assert!(counts.last() >= MANY, "a frame of the game");
        // Frames presented without a submission are passed over: the last
        // one with any (frame 3, one) is what counts.
        counts.sent(5);
        assert_eq!(counts.last(), 1);
    }

    /// Kept awake while the title submits, in frames of many submissions:
    /// not in a menu's frames of three, not once it is quiet, and in the
    /// comparing mode only on its turns.
    #[test]
    fn the_card_is_kept_awake_only_through_busy_frames() {
        let (last, now) = (1_000, 1_100);
        assert!(wanted_at(last, now, 30, Mode::On), "a frame of the game");
        assert!(!wanted_at(last, now, 3, Mode::On), "a menu's frame");
        assert!(!wanted_at(last, now, MANY - 1, Mode::On));
        assert!(wanted_at(last, now, MANY, Mode::On));
        assert!(!wanted_at(last, last + QUIET_MS, 30, Mode::On), "quiet");
        assert!(!wanted_at(0, now, 30, Mode::On), "nothing submitted yet");
        // `turns`: on in odd turns only.
        assert!(!wanted_at(last, now, 30, Mode::ByTurns));
        assert!(wanted_at(TURN_MS + 10, TURN_MS + 20, 30, Mode::ByTurns));
    }
}
