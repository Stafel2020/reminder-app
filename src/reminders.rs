//! # Reminders Module
//!
//! Handles playing sound notifications and setting up timed reminders with system notifications.
//! Supports different implementations for Windows and non-Windows platforms.

use std::{thread, time::Duration};

use smol::Timer;
use std::io::Cursor;
use uuid::Uuid;

/// Plays a ping sound using the embedded MP3 file.
/// Spawns a new thread to handle audio playback without blocking the main thread.
pub fn play_sound() {
    thread::spawn(|| {
        // Note: Previous implementation using rodio Sink is commented out
        // let (_stream, stream_handle) = OutputStream::try_default().unwrap();
        // let source = Decoder::new(file).unwrap();
        // let sink = Sink::try_new(&stream_handle).unwrap();
        // sink.append(source);

        let ping = include_bytes!("../assets/ping.mp3");
        let file = Cursor::new(&ping[..]);
        let stream_handle =
            rodio::OutputStreamBuilder::open_default_stream().expect("open default audio stream");
        let sink = rodio::play(stream_handle.mixer(), file).unwrap();
        sink.sleep_until_end();
    })
    .join()
    .unwrap();
}

/// Sets a reminder that waits for the specified duration, then plays a sound and shows a system notification.
/// Returns the UUID of the reminder.
///
/// # Arguments
/// * `summary` - The text to display in the notification
/// * `duration` - How long to wait before triggering the reminder
/// * `id` - Unique identifier for the reminder
///
/// # Platform-specific behavior
/// On non-Windows platforms, uses `notify_rust` for desktop notifications.
#[cfg(not(target_os = "windows"))]
pub async fn set_reminder(summary: String, duration: Duration, id: Uuid) -> Uuid {
    use notify_rust::Notification;

    let _ = Timer::after(duration).await;

    play_sound();

    let _ = Notification::new().summary(&summary).show();

    id
}

/// Sets a reminder that waits for the specified duration, then plays a sound and shows a Windows toast notification.
/// Returns the UUID of the reminder.
///
/// # Arguments
/// * `summary` - The text to display in the toast notification
/// * `duration` - How long to wait before triggering the reminder
/// * `id` - Unique identifier for the reminder
///
/// # Platform-specific behavior
/// On Windows, uses `winrt_toast_reborn` for toast notifications.
#[cfg(target_os = "windows")]
pub async fn set_reminder(summary: String, duration: Duration, id: Uuid) -> Uuid {
    use winrt_toast_reborn::{Toast, ToastDuration, ToastManager};

    let _ = Timer::after(duration).await;

    play_sound();

    let manager = ToastManager::new(ToastManager::POWERSHELL_AUM_ID);

    let mut toast = Toast::new();

    toast.text1(&summary).duration(ToastDuration::Long);

    manager.show(&toast).expect("Failed to show toast");

    id
}
