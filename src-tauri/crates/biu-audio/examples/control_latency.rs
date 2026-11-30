use std::path::PathBuf;
use std::time::{Duration, Instant};

use biu_audio::{PlaybackState, Player};

fn p95(samples: &mut [Duration]) -> Duration {
    samples.sort();
    samples[(samples.len() as f64 * 0.95) as usize]
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/audio/m0");
    let track = root.join("tone.flac");
    let player = Player::new()?;
    player.load(&track);
    player.play();
    std::thread::sleep(Duration::from_millis(500));

    let mut pause = Vec::with_capacity(100);
    let mut play = Vec::with_capacity(100);
    let mut seek = Vec::with_capacity(100);
    let mut volume = Vec::with_capacity(100);

    for index in 0..100 {
        let started = Instant::now();
        player.pause();
        while player.snapshot().state != PlaybackState::Paused
            && started.elapsed() < Duration::from_millis(200)
        {
            std::thread::sleep(Duration::from_millis(1));
        }
        pause.push(started.elapsed());

        let started = Instant::now();
        player.play();
        while player.snapshot().state != PlaybackState::Playing
            && started.elapsed() < Duration::from_millis(200)
        {
            std::thread::sleep(Duration::from_millis(1));
        }
        play.push(started.elapsed());

        let started = Instant::now();
        player.seek_ms(500 + (index as u64 * 7) % 1_000);
        seek.push(started.elapsed());

        let started = Instant::now();
        player.set_volume(0.4 + (index as f32 % 10.0) / 20.0);
        volume.push(started.elapsed());
    }

    player.stop();
    println!(
        "AUD-11 control latency (core calls, n=100): pause_p95={:?} play_p95={:?} seek_p95={:?} volume_p95={:?}",
        p95(&mut pause),
        p95(&mut play),
        p95(&mut seek),
        p95(&mut volume)
    );
    Ok(())
}
