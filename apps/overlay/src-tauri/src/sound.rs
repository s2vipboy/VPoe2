// SPDX-License-Identifier: GPL-3.0-or-later
//! Một tiếng "ding" ngắn báo khách trade mới. Âm tự tổng hợp nên không kèm file nào.

const RATE: u32 = 44_100;
/// (tần số Hz, bắt đầu ở giây thứ).
const NOTES: [(f64, f64); 2] = [(988.0, 0.0), (1319.0, 0.11)];
const SECS: f64 = 0.55;

/// File WAV mono 16-bit trong bộ nhớ. `volume` 0–100.
fn wav(volume: u8) -> Vec<u8> {
    // Tai nghe theo thang log: bình phương để thanh kéo đều tay.
    let gain = (f64::from(volume.min(100)) / 100.0).powi(2) * 0.45;
    let n = (f64::from(RATE) * SECS) as u32;
    let data = n * 2;
    let mut out = Vec::with_capacity(44 + data as usize);
    out.extend(b"RIFF");
    out.extend((36 + data).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend(1u16.to_le_bytes()); // PCM
    out.extend(1u16.to_le_bytes()); // mono
    out.extend(RATE.to_le_bytes());
    out.extend((RATE * 2).to_le_bytes());
    out.extend(2u16.to_le_bytes());
    out.extend(16u16.to_le_bytes());
    out.extend(b"data");
    out.extend(data.to_le_bytes());
    for i in 0..n {
        let t = f64::from(i) / f64::from(RATE);
        let s: f64 = NOTES
            .iter()
            .filter(|(_, at)| t >= *at)
            .map(|(hz, at)| {
                let d = t - at;
                // Vào dần 4 ms cho khỏi lụp bụp, rồi tắt dần.
                (d / 0.004).min(1.0) * (-d * 11.0).exp() * (d * hz * std::f64::consts::TAU).sin()
            })
            .sum();
        out.extend((((s * gain).clamp(-1.0, 1.0) * f64::from(i16::MAX)) as i16).to_le_bytes());
    }
    out
}

/// Kêu một tiếng trên luồng riêng. Đang kêu thì bỏ qua, để nhiều khách tới cùng lúc không thành một tràng.
pub fn ding(volume: u8) {
    use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
    static BUSY: AtomicBool = AtomicBool::new(false);
    if volume == 0 || BUSY.swap(true, SeqCst) {
        return;
    }
    std::thread::spawn(move || {
        play(&wav(volume));
        BUSY.store(false, SeqCst);
    });
}

#[cfg(windows)]
fn play(wav: &[u8]) {
    use windows_sys::Win32::Media::Audio::{PlaySoundW, SND_MEMORY, SND_NODEFAULT, SND_SYNC};
    // SAFETY: SND_SYNC chỉ trả về khi phát xong nên bộ nhớ còn sống suốt lúc phát.
    unsafe { PlaySoundW(wav.as_ptr().cast(), std::ptr::null_mut(), SND_MEMORY | SND_SYNC | SND_NODEFAULT) };
}

#[cfg(not(windows))]
fn play(_wav: &[u8]) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wav_is_valid_and_scales() {
        let peak = |v: u8| wav(v)[44..].chunks(2).map(|c| i16::from_le_bytes([c[0], c[1]]).unsigned_abs()).max().unwrap();
        let w = wav(100);
        assert_eq!(u32::from_le_bytes(w[4..8].try_into().unwrap()) as usize, w.len() - 8);
        assert_eq!(u32::from_le_bytes(w[40..44].try_into().unwrap()) as usize, w.len() - 44);
        assert!(peak(0) == 0 && peak(30) > 100 && peak(30) < peak(60) && peak(60) < peak(100));
        assert!(peak(100) < i16::MAX as u16, "không vỡ tiếng");
    }

    /// Windows nhận file âm (kêu thật, nhỏ): `cargo test -p poe2-overlay live_ding -- --ignored`
    #[test]
    #[ignore]
    #[cfg(windows)]
    fn live_ding() {
        use windows_sys::Win32::Media::Audio::{PlaySoundW, SND_MEMORY, SND_NODEFAULT, SND_SYNC};
        let w = wav(15);
        // SAFETY: như `play`.
        assert_ne!(unsafe { PlaySoundW(w.as_ptr().cast(), std::ptr::null_mut(), SND_MEMORY | SND_SYNC | SND_NODEFAULT) }, 0);
    }
}
