use std::{thread, time::Duration};

use smol::Timer;
use std::io::Cursor;
use uuid::Uuid;

/// Plays ping sound (`../assets/ping.mp3`) (non-blocking)
pub fn play_sound() {
    thread::spawn(|| {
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

/// Sets an OS notitication
/// For Linux and MacOS uses `notify_rust`
#[cfg(not(target_os = "windows"))]
pub async fn set_reminder(summary: String, duration: Duration, id: Uuid) -> Uuid {
    use notify_rust::Notification;

    let _ = Timer::after(duration).await;

    play_sound();

    let _ = Notification::new().summary(&summary).show();

    id
}

/// Sets an OS notification
/// For windows uses `winrt_toast_reborn`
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
