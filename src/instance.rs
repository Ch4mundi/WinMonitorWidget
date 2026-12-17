//! Only one widget runs at a time: starting it again brings the running one to the front.

use std::sync::Arc;
use std::thread;

use tokio::sync::Notify;
use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError, HANDLE, WAIT_OBJECT_0};
use windows::Win32::System::Threading::{CreateEventW, INFINITE, SetEvent, WaitForSingleObject};
use windows::core::{PCWSTR, w};

/// The first widget creates this Windows event and waits for it, every later one only sets it.
/// "Local" means per signed-in user.
const EVENT: PCWSTR = w!("Local\\WinMonitorWidget-show");

/// Notified when the program was started again.
pub type ShowRequests = Arc<Notify>;

/// Makes this the only widget. Returns `None` if there already is one, which then shows itself.
pub fn claim() -> Option<ShowRequests> {
    let requests = ShowRequests::default();
    // SAFETY: the name is a null-terminated literal. The event resets itself after each wait.
    let event = match unsafe { CreateEventW(None, false, false, EVENT) } {
        Ok(event) => event,
        // Better two widgets than none
        Err(error) => {
            eprintln!("Cannot check for a running widget: {error}");
            return Some(requests);
        }
    };
    // SAFETY: no preconditions. It must directly follow the call it asks about.
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        // SAFETY: the handle is open.
        if let Err(error) = unsafe { SetEvent(event) } {
            eprintln!("Cannot show the running widget: {error}");
        }
        return None;
    }

    // A handle may be used on any thread, but its type does not say so
    let event = event.0 as usize;
    let sender = requests.clone();
    thread::Builder::new()
        .name("show requests".to_string())
        .spawn(move || {
            // SAFETY: the handle stays open until the program ends.
            while unsafe { WaitForSingleObject(HANDLE(event as *mut _), INFINITE) } == WAIT_OBJECT_0
            {
                sender.notify_one();
            }
        })
        .expect("cannot start the thread for show requests");
    Some(requests)
}
