//! pa3ds's own tones: a cursor's a sine, a moment's a triangle.

use crate::core::tones::{FADE, LENGTH, RATE, Voice, Wave, sine, triangle};
use crate::py;

/// How loud a tone is on average against its peak, past its fade in: a sine's is 0.71, a
/// triangle's 0.58, its sound spread over more of its harmonics.
fn evenness(wave: Wave) -> f64 {
    let mut voice = Voice::new();
    voice.play(0.0, 0.5, wave);
    let rendered = voice
        .render(py::round(RATE as f64 * LENGTH).unwrap(), 1.0)
        .unwrap();
    let left: Vec<f64> = rendered
        .as_chunks::<4>()
        .0
        .iter()
        .map(|frame| f64::from(i16::from_le_bytes([frame[0], frame[1]])))
        .collect();
    let left = &left[py::round(RATE as f64 * FADE).unwrap() as usize + 1..];
    let loudest = left.iter().map(|s| s.abs()).fold(0.0, f64::max);
    (left.iter().map(|s| s * s).sum::<f64>() / left.len() as f64).sqrt() / loudest
}

/// A clock's tick, the way up walks turning and a trainer's count as beeps were hard to hear
/// as sines, which sound softer than they are.
#[test]
fn test_a_moment_is_a_triangle_and_a_cursor_a_sine() {
    assert!(evenness(sine) > 0.68);
    assert!(evenness(triangle) < 0.62);
}

/// How many beeps a voice sounds in the next `seconds`: runs of sound between silences.
fn beeps(voice: &mut Voice, seconds: f64) -> i64 {
    let (mut count, mut sounding) = (0, false);
    let rendered = voice
        .render(py::round(RATE as f64 * seconds).unwrap(), 1.0)
        .unwrap();
    for frame in rendered.as_chunks::<4>().0 {
        let now = frame.iter().any(|&byte| byte != 0);
        count += i64::from(now && !sounding);
        sounding = now;
    }
    count
}

/// The Poké Finder's aim: a beep each tenth of a second on the crosshair, told again each poll,
/// a fifth of a second apart, without a telling's beep of its own.
#[test]
fn test_a_pulse_keeps_its_beat_between_polls() {
    let mut voice = Voice::new();
    voice.pulse(0.5, 0.5, 0.1, 1.0);
    assert_eq!(beeps(&mut voice, 0.28), 3);
    voice.pulse(0.5, 0.5, 0.1, 1.0);
    assert_eq!(beeps(&mut voice, 0.2), 2);
    // Half a second apart off it; and not told again, it stops.
    voice.pulse(0.2, 0.5, 0.5, 1.0);
    assert_eq!(beeps(&mut voice, 2.0), 2);
    assert!(!voice.sounding());
    // Hushed in a beep, it fades out of it and beeps no more.
    voice.pulse(0.5, 0.5, 0.1, 1.0);
    assert_eq!(beeps(&mut voice, 0.02), 1);
    voice.hush();
    voice
        .render(py::round(RATE as f64 * FADE).unwrap() + 1, 1.0)
        .unwrap();
    assert_eq!(beeps(&mut voice, 0.5), 0);
    assert!(!voice.sounding());
}
