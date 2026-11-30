use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use biu_audio::probe_path;
use biu_ipc::QueueItemDto;
use biuplayer_lib::queue::{AudioQueue, PlayMode};

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../fixtures/audio")
}

fn item(path: &Path) -> QueueItemDto {
    QueueItemDto {
        path: path.to_string_lossy().into_owned(),
        title: path.file_name().unwrap().to_string_lossy().into_owned(),
        artist: Some("fixture".into()),
        album: None,
        duration_ms: Some(2_000.0),
    }
}

fn temp_session(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "biu-queue-{}-{}-{name}.json",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ))
}

/// AUD-02: a corrupt file must fail probing, and the queue must be able to
/// advance past it to a playable track.
#[test]
fn corrupt_file_is_skipped_for_next_playable_track() {
    let root = fixtures();
    let bad = root.join("bad/truncated.flac");
    let good = root.join("m0/tone.flac");
    assert!(probe_path(&bad).is_err(), "corrupt fixture must fail");
    assert!(probe_path(&good).is_ok(), "good fixture must decode");

    let mut queue = AudioQueue::new(temp_session("skip"));
    queue.replace(vec![item(&bad), item(&good)], 0, PlayMode::ListLoop);

    let next = queue.next_index().expect("next track");
    assert_eq!(next, 1);
    let chosen = &queue.items()[next];
    assert!(probe_path(Path::new(&chosen.path)).is_ok());
}

/// PL-08: queue bookkeeping must stay responsive with 1,000 items.
#[test]
fn queue_operations_stay_under_latency_budget_with_1000_items() {
    let items: Vec<QueueItemDto> = (0..1_000)
        .map(|index| QueueItemDto {
            path: format!("/music/{index}.flac"),
            title: format!("Track {index}"),
            artist: Some("artist".into()),
            album: Some("album".into()),
            duration_ms: Some(180_000.0),
        })
        .collect();

    let mut queue = AudioQueue::new(temp_session("perf"));
    let started = Instant::now();
    queue.replace(items, 0, PlayMode::ListLoop);
    let replace = started.elapsed();

    let mut next_samples = Vec::with_capacity(1_000);
    for _ in 0..1_000 {
        let started = Instant::now();
        assert!(queue.next_index().is_some());
        next_samples.push(started.elapsed());
    }

    let mut jump_samples = Vec::with_capacity(200);
    for index in (0..200).rev() {
        let started = Instant::now();
        assert_eq!(queue.jump(index), Some(index));
        jump_samples.push(started.elapsed());
    }

    let p95 = |samples: &mut Vec<Duration>| {
        samples.sort();
        samples[(samples.len() as f64 * 0.95) as usize]
    };
    let next_p95 = p95(&mut next_samples);
    let jump_p95 = p95(&mut jump_samples);
    println!("PL-08 replace={replace:?} next_p95={next_p95:?} jump_p95={jump_p95:?}");
    assert!(replace < Duration::from_millis(50), "replace too slow");
    assert!(next_p95 < Duration::from_millis(5), "next too slow");
    assert!(jump_p95 < Duration::from_millis(50), "jump too slow");
}
