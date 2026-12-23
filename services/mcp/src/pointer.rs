//! A mouse for an AI: plugged in for one click, and left in until it's felt.
//! It goes to the corner by place, never by a great leap: after a leap past the
//! edge, Kalibre, Windows apps and every other X11 window miss the click
//! (tools/test-desk.py).

use kos_bus::{Fault, Result};
use std::{thread::sleep, time::Duration};
use wayland_client::{delegate_noop, globals::{registry_queue_init, GlobalListContents}, protocol::{wl_pointer::ButtonState, wl_registry, wl_seat::WlSeat}, Connection, Dispatch, QueueHandle};
use wayland_protocols_wlr::virtual_pointer::v1::client::{zwlr_virtual_pointer_manager_v1::ZwlrVirtualPointerManagerV1, zwlr_virtual_pointer_v1::ZwlrVirtualPointerV1};

struct Hand;
impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Hand {
    fn event(_: &mut Self, _: &wl_registry::WlRegistry, _: wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
}
delegate_noop!(Hand: ignore WlSeat);
delegate_noop!(Hand: ZwlrVirtualPointerManagerV1);
delegate_noop!(Hand: ZwlrVirtualPointerV1);

/// Linux's names for them.
fn code(button: &str) -> Result<u32> {
    match button {
        "left" => Ok(0x110),
        "right" => Ok(0x111),
        "middle" => Ok(0x112),
        _ => Err("A button is left, right or middle.".into()),
    }
}

/// The time as mice tell it: since the computer started, always onwards.
fn now() -> u32 {
    let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut t) };
    (t.tv_sec as u64 * 1000 + t.tv_nsec as u64 / 1_000_000) as u32
}

/// Clicks at a place on the desk, in points from its top left.
pub fn click(x: i64, y: i64, button: &str, times: u32) -> Result<()> {
    let button = code(button)?;
    let no = |e: String| Fault(format!("The desk didn’t take the click: {e}."));
    let c = Connection::connect_to_env().map_err(|e| no(e.to_string()))?;
    let (globals, mut queue) = registry_queue_init::<Hand>(&c).map_err(|e| no(e.to_string()))?;
    let q = queue.handle();
    let mice: ZwlrVirtualPointerManagerV1 = globals.bind(&q, 1..=1, ()).map_err(|e| no(e.to_string()))?;
    let mouse = mice.create_virtual_pointer(None, &q, ());
    let mut felt = |ms: u64| -> Result<()> {
        mouse.frame();
        queue.roundtrip(&mut Hand).map_err(|e| no(e.to_string()))?;
        sleep(Duration::from_millis(ms));
        Ok(())
    };
    // The corner's the one place that can be named without knowing the desk's size.
    mouse.motion_absolute(now(), 0, 0, 1, 1);
    felt(20)?;
    mouse.motion(now(), x as f64, y as f64);
    felt(100)?;
    for _ in 0..times {
        mouse.button(now(), button, ButtonState::Pressed);
        felt(50)?;
        mouse.button(now(), button, ButtonState::Released);
        felt(80)?;
    }
    Ok(())
}
