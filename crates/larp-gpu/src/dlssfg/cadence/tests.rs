use super::*;

#[test]
fn coverage_counts_complete_batches_and_excludes_rejected_presents() {
    let mut meter = Meter::default();
    let t = Instant::now();
    for i in 0..6 {
        meter.record(t + Duration::from_millis(i * 6), i == 5, true, 0, false);
    }
    assert_eq!((meter.batches, meter.accepted, meter.rejected), (1, 6, 0));
    assert_eq!(meter.worst_gap, Duration::from_millis(6));
    meter.record(t + Duration::from_millis(36), false, false, 1, false);
    meter.record(t + Duration::from_millis(42), true, true, 3, true);
    assert_eq!((meter.batches, meter.accepted, meter.rejected), (2, 7, 1));
    assert_eq!((meter.late, meter.forced), (1, 3));
    assert_eq!(meter.worst_gap, Duration::from_millis(12));
    assert_eq!(
        meter.accepted + meter.rejected + meter.late + meter.forced,
        6 * meter.batches
    );
}

#[test]
fn alternating_cpu_lead_does_not_interrupt_a_steady_gpu() {
    let mut clock = Schedule::default();
    let t = Instant::now();
    let ms = Duration::from_millis;
    let mut seen = Vec::new();
    for i in 0..3650 {
        let sent = i / 36;
        if sent < 100 && i % 36 == 14 * (sent % 2) {
            assert!(!clock.full());
            clock.push(sent + 1, 5, ms(36));
        }
        let finished = if i < 48 { 0 } else { 1 + (i - 48) / 36 };
        if let Tick::Show(pic) = clock.tick(finished, t + ms(i)) {
            assert_eq!(pic.skipped, 0);
            assert!(pic.fence <= finished);
            seen.push(i);
        }
    }
    assert_eq!(seen.len(), 600);
    assert!(seen.windows(2).all(|w| w[1] - w[0] == 6));
}

#[test]
fn steady_gpu_lag_leaves_six_distinct_slots_per_frame() {
    let start = Instant::now();
    let ms = Duration::from_millis;
    for (each, period) in [(4, 30), (5, 36)] {
        let mut clock = Schedule::default();
        let mut output = Vec::new();
        let mut sent = 0;
        for t in 0..=(100 * period + 24) {
            if t % period == 0 && sent < 100 {
                sent += 1;
                clock.push(sent, each, ms(period));
            }
            let finished = if t < 24 { 0 } else { 1 + (t - 24) / period };
            if let Tick::Show(pic) = clock.tick(finished, start + ms(t)) {
                assert_eq!(pic.skipped, 0);
                assert!(pic.fence <= finished);
                output.push((t, pic));
            }
        }
        println!(
            "{}x, {} submissions, {} sub-ms gaps",
            each + 1,
            output.len(),
            output.windows(2).filter(|p| p[1].0 == p[0].0).count()
        );
        assert_eq!(output.len(), 100 * (each as usize + 1));
        for (i, (at, pic)) in output.iter().enumerate() {
            assert_eq!(*at, 24 + 6 * i as u64);
            let k = i % (each as usize + 1);
            assert_eq!(pic.fence, 1 + i as u64 / u64::from(each + 1));
            assert!(
                pic.shown
                    == if k == each as usize {
                        Shown::Kept
                    } else {
                        Shown::Generated(k)
                    }
            );
        }
        assert!(clock.is_empty());
    }
}

#[test]
fn a_new_cpu_frame_cannot_cancel_pictures_that_are_still_on_time() {
    let mut clock = Schedule::default();
    let t = Instant::now();
    let ms = Duration::from_millis;
    clock.push(8, 5, ms(36));
    assert!(matches!(clock.tick(7, t), Tick::Fence));
    assert!(matches!(clock.tick(8, t), Tick::Show(_)));
    clock.push(9, 5, ms(36));
    assert!(matches!(clock.tick(8,t + ms(1)), Tick::At(at) if at==t + ms(6)));
    for n in 1..=5 {
        let Tick::Show(pic) = clock.tick(8, t + ms(n * 6)) else {
            panic!("missing {n}")
        };
        assert_eq!(pic.fence, 8);
        assert_eq!(pic.skipped, 0);
        assert_eq!(pic.slot, 0);
    }
    assert!(matches!(clock.tick(8, t + ms(40)), Tick::Fence));
}

#[test]
fn a_stall_sheds_only_stale_generated_frames_and_leaves_space_after_the_original() {
    let mut clock = Schedule::default();
    let t = Instant::now();
    let ms = Duration::from_millis;
    clock.push(1, 5, ms(36));
    assert!(matches!(clock.tick(1, t), Tick::Show(_)));
    clock.push(2, 5, ms(36));
    let Tick::Show(pic) = clock.tick(2, t + ms(40)) else {
        panic!("lost original")
    };
    assert!(pic.shown == Shown::Kept);
    assert_eq!(pic.skipped, 4);
    assert!(matches!(clock.tick(2,t+ms(40)), Tick::At(at) if at>=t+ms(43)));
    let Tick::Show(pic) = clock.tick(2, t + ms(44)) else {
        panic!("lost next batch")
    };
    assert_eq!(pic.fence, 2);
    assert!(pic.shown == Shown::Generated(0));
}

#[test]
fn overload_and_mode_changes_flush_originals_once_in_order_before_set_reuse() {
    let mut clock = Schedule::default();
    let ms = Duration::from_millis;
    let start = Instant::now();
    for n in 1..=3 {
        assert!(!clock.full());
        clock.push(n, 5, ms(36));
    }
    assert!(clock.full());
    let Tick::Show(_) = clock.tick(1, start) else {
        panic!("no first picture")
    };
    let old = clock.finish_oldest().unwrap();
    assert_eq!((old.slot, old.fence, old.skipped), (0, 1, 4));
    assert!(old.shown == Shown::Kept);
    assert_eq!(clock.slot(), 0);
    clock.push(4, 4, ms(30));
    for n in 2..=4 {
        let old = clock.finish_oldest().unwrap();
        assert!(old.shown == Shown::Kept);
        assert_eq!(old.fence, n);
        assert_eq!(old.skipped, if n == 4 { 4 } else { 5 });
    }
    assert!(clock.finish_oldest().is_none());
}

#[test]
fn a_late_wake_can_recover_before_the_same_original_deadline() {
    let t = Instant::now();
    let ms = Duration::from_millis;
    let mut clock = Schedule::default();
    clock.push(1, 5, ms(36));
    // Original slots 0, 6, 12, 18, 24, 30. One wake-up arrives a whole
    // slot late but there is still room for four useful intervals.
    let mut seen = Vec::new();
    for i in 0..=32 {
        if (1..12).contains(&i) {
            continue;
        }
        if let Tick::Show(pic) = clock.tick(1, t + ms(i)) {
            assert_eq!(pic.skipped, 0, "unnecessary drop at {i}");
            seen.push((i, pic.shown));
        }
    }
    assert_eq!(seen.len(), 6);
    assert!(seen.windows(2).all(|w| w[1].0 - w[0].0 >= 4));
    assert!(seen[5] == (30, Shown::Kept));
    assert!(clock.is_empty());
}

#[test]
fn a_stalled_batch_only_skips_what_no_longer_fits() {
    let t = Instant::now();
    let ms = Duration::from_millis;
    let mut clock = Schedule::default();
    clock.push(1, 5, ms(36));
    assert!(matches!(clock.tick(1, t), Tick::Show(_)));
    let Tick::Show(pic) = clock.tick(1, t + ms(21)) else {
        panic!("lost generated picture")
    };
    assert!(pic.shown == Shown::Generated(3));
    assert_eq!(pic.skipped, 2);
    let Tick::Show(next) = clock.tick(1, t + ms(26)) else {
        panic!("lost last generated picture")
    };
    assert!(next.shown == Shown::Generated(4));
    let Tick::Show(kept) = clock.tick(1, t + ms(30)) else {
        panic!("delayed original")
    };
    assert!(kept.shown == Shown::Kept);
}

#[test]
fn a_wake_just_before_the_real_frame_does_not_burst_or_present_it_early() {
    let t = Instant::now();
    let us = Duration::from_micros;
    let mut clock = Schedule::default();
    clock.push(1, 5, us(36000));
    for n in 0..4 {
        assert!(matches!(clock.tick(1, t + us(n * 6000)), Tick::Show(_)));
    }
    assert!(matches!(clock.tick(1, t + us(29900)), Tick::At(at) if at == t + us(30000)));
    let Tick::Show(real) = clock.tick(1, t + us(30000)) else {
        panic!("missing original")
    };
    assert!(real.shown == Shown::Kept);
    assert_eq!(real.skipped, 1);
    assert!(clock.is_empty());
}

#[test]
fn a_slow_submit_leaves_room_for_the_original_even_when_the_wake_is_on_time() {
    let t = Instant::now();
    let ms = Duration::from_millis;
    let mut clock = Schedule::default();
    clock.push(1, 5, ms(36));
    let Tick::Show(first) = clock.tick(1, t) else {
        panic!("no first picture")
    };
    clock.sent(t + ms(27), first, true, false);
    assert!(matches!(clock.tick(1, t + ms(28)), Tick::At(at) if at == t + ms(30)));
    let Tick::Show(pic) = clock.tick(1, t + ms(30)) else {
        panic!("missing original")
    };
    assert!(pic.shown == Shown::Kept);
    assert_eq!(pic.skipped, 4);
}

#[test]
fn time_in_present_is_not_added_on_top_of_each_interval() {
    let mut clock = Schedule::default();
    let t = Instant::now();
    let ms = Duration::from_millis;
    clock.push(1, 5, ms(36));
    for n in 0..=5 {
        let now = t + ms(n * 6);
        let Tick::Show(pic) = clock.tick(1, now) else {
            panic!("ordinary 2 ms Present delayed picture {n}");
        };
        assert_eq!(pic.skipped, 0);
        clock.sent(now + ms(2), pic, true, false);
    }
    assert!(clock.is_empty());
}

#[test]
fn an_overdue_original_is_not_submitted_directly_after_a_blocked_present() {
    let t = Instant::now();
    let ms = Duration::from_millis;
    let mut clock = Schedule::default();
    clock.push(1, 5, ms(36));
    let Tick::Show(first) = clock.tick(1, t) else {
        panic!("no first picture")
    };
    clock.sent(t + ms(40), first, true, false);
    let Tick::At(next) = clock.tick(1, t + ms(40)) else {
        panic!("burst after blocked present")
    };
    assert!(next >= t + ms(41) && next <= t + ms(42));
    let Tick::Show(pic) = clock.tick(1, next) else {
        panic!("missing original")
    };
    assert!(pic.shown == Shown::Kept);
    assert_eq!(pic.skipped, 4);
    assert!(clock.is_empty());
}

#[test]
fn half_a_slot_is_enough_to_keep_the_last_generated_picture() {
    let mut clock = Schedule::default();
    let t = Instant::now();
    let ms = Duration::from_millis;
    clock.push(1, 5, ms(36));
    for n in 0..4 {
        assert!(matches!(clock.tick(1, t + ms(n * 6)), Tick::Show(_)));
    }
    let Tick::Show(pic) = clock.tick(1, t + ms(27)) else {
        panic!("last slot was discarded")
    };
    assert!(pic.shown == Shown::Generated(4));
    let Tick::Show(pic) = clock.tick(1, t + ms(30)) else {
        panic!("delayed real picture")
    };
    assert!(pic.shown == Shown::Kept);
}

#[test]
fn recovery_after_a_slow_present_keeps_half_a_slot_between_submissions() {
    let t = Instant::now();
    let us = Duration::from_micros;
    let mut clock = Schedule::default();
    clock.push(1, 5, us(36000));
    let Tick::Show(pic) = clock.tick(1, t) else { panic!("missing first frame") };
    let released = t + us(9200);
    clock.sent(released, pic, true, false);
    let Tick::At(next) = clock.tick(1, released) else { panic!("missed wait") };
    assert!(next >= released + us(3000));
    let mut now = next;
    for expected in 1..=5 {
        if expected > 1 {
            let Tick::At(next) = clock.tick(1, now) else { panic!("no spacing") };
            assert!(next >= now + us(3000));
            now = next;
        }
        let Tick::Show(pic) = clock.tick(1, now) else { panic!("not recovered") };
        assert_eq!(pic.skipped, 0);
        if expected == 5 {
            assert!(pic.shown == Shown::Kept);
            assert_eq!(now, t + us(30000));
        } else {
            assert!(pic.shown == Shown::Generated(expected));
        }
        now += us(200);
        clock.sent(now, pic, true, false);
    }
}
