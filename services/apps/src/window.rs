//! The door sandboxed apps' windows come in by.
//!
//! The desktop is told (security-context-v1) that whoever comes through this
//! socket is an app, so it never offers them what only KalibreOS's own parts
//! may do: look at the screen, type into other windows, draw over the desk.

use kos_bus::{Fault, Result};
use std::os::fd::{AsFd, OwnedFd};
use std::os::unix::net::UnixListener;
use std::path::Path;
use wayland_client::globals::{registry_queue_init, GlobalListContents};
use wayland_client::protocol::wl_registry::WlRegistry;
use wayland_client::{delegate_noop, Connection, Dispatch, QueueHandle};
use wayland_protocols::wp::security_context::v1::client::{
    wp_security_context_manager_v1::WpSecurityContextManagerV1 as Manager, wp_security_context_v1::WpSecurityContextV1 as Context,
};

struct Quiet;
delegate_noop!(Quiet: Manager);
delegate_noop!(Quiet: Context);
impl Dispatch<WlRegistry, GlobalListContents> for Quiet {
    fn event(_: &mut Self, _: &WlRegistry, _: <WlRegistry as wayland_client::Proxy>::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
}

/// Opens the door; it stays open for as long as what's returned is kept.
pub fn door(path: &Path) -> Result<OwnedFd> {
    let wrong = |e: &dyn std::fmt::Display| Fault(format!("The desktop won’t keep apps’ windows apart: {e}"));
    let desk = Connection::connect_to_env().map_err(|e| wrong(&e))?;
    let (globals, mut queue) = registry_queue_init::<Quiet>(&desk).map_err(|e| wrong(&e))?;
    let manager: Manager = globals.bind(&queue.handle(), 1..=1, ()).map_err(|e| wrong(&e))?;
    let _ = std::fs::remove_file(path);
    let listener = UnixListener::bind(path)?;
    let (ours, theirs) = std::os::unix::net::UnixStream::pair()?;
    let context = manager.create_listener(listener.as_fd(), theirs.as_fd(), &queue.handle(), ());
    context.set_sandbox_engine("org.kalibre.os".into());
    context.set_app_id("app".into());
    context.commit();
    context.destroy();
    queue.roundtrip(&mut Quiet).map_err(|e| wrong(&e))?;
    Ok(ours.into())
}
