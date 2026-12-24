use crate::state::{AppState, TimerDuration, format_hms};

#[test]
fn test_is_packaged_is_false_outside_msix() {
    // cargo test runs unpackaged; inside an MSIX package is_packaged() takes the
    // StartupTask path in the tray menu instead of the registry Run key.
    assert!(!crate::autostart::is_packaged());
}

#[test]
fn test_format_hms() {
    assert_eq!(format_hms(0), "0:00");
    assert_eq!(format_hms(9), "0:09");
    assert_eq!(format_hms(65), "1:05");
    assert_eq!(format_hms(3599), "59:59");
    assert_eq!(format_hms(3661), "1:01:01");
}

#[test]
fn test_toggle_mode_turns_active_mode_off() {
    let mut state = AppState::new();
    state.toggle_mode(TimerDuration::Minutes(15));
    assert_eq!(state.current_mode, TimerDuration::Minutes(15));
    // Same row again turns it off, like the Auto reset toggle.
    state.toggle_mode(TimerDuration::Minutes(15));
    assert_eq!(state.current_mode, TimerDuration::Off);
    assert_eq!(state.remaining_seconds, 0);
    // A different row switches modes instead of toggling off.
    state.toggle_mode(TimerDuration::Hours(2));
    assert_eq!(state.current_mode, TimerDuration::Hours(2));
    assert_eq!(state.remaining_seconds, 7200);
    state.toggle_mode(TimerDuration::Infinite);
    assert_eq!(state.current_mode, TimerDuration::Infinite);
    state.toggle_mode(TimerDuration::Infinite);
    assert_eq!(state.current_mode, TimerDuration::Off);
}

#[test]
fn test_status_label() {
    let mut state = AppState::new();
    assert_eq!(state.status_label(), "Off");
    state.set_mode(TimerDuration::Minutes(15));
    state.remaining_seconds = 3600 + 65;
    assert_eq!(state.status_label(), "Awake — 1:01:05 left");
    state.set_mode(TimerDuration::Infinite);
    assert_eq!(state.status_label(), "Awake — always on");
}

#[test]
fn test_timer_cycle_sequence() {
    let mut state = AppState::new();
    assert_eq!(state.current_mode, TimerDuration::Off);
    assert_eq!(state.cycle_next(), TimerDuration::Minutes(5));
    assert_eq!(state.remaining_seconds, 5 * 60);
    assert_eq!(state.cycle_next(), TimerDuration::Minutes(15));
    assert_eq!(state.remaining_seconds, 15 * 60);
    assert_eq!(state.cycle_next(), TimerDuration::Minutes(30));
    assert_eq!(state.remaining_seconds, 30 * 60);
    assert_eq!(state.cycle_next(), TimerDuration::Hours(1));
    assert_eq!(state.remaining_seconds, 3600);
    assert_eq!(state.cycle_next(), TimerDuration::Hours(2));
    assert_eq!(state.remaining_seconds, 7200);
    assert_eq!(state.cycle_next(), TimerDuration::Hours(4));
    assert_eq!(state.remaining_seconds, 14400);
    assert_eq!(state.cycle_next(), TimerDuration::Infinite);
    assert_eq!(state.remaining_seconds, 0);
    assert_eq!(state.cycle_next(), TimerDuration::Off);
}

#[test]
fn test_tick_countdown_and_expiration() {
    let mut state = AppState::new();
    state.set_mode(TimerDuration::Minutes(15));
    state.remaining_seconds = 2;
    assert!(!state.tick());
    assert_eq!(state.remaining_seconds, 1);
    assert_eq!(state.current_mode, TimerDuration::Minutes(15));
    assert!(state.tick());
    assert_eq!(state.remaining_seconds, 0);
    assert_eq!(state.current_mode, TimerDuration::Off);
}

#[test]
fn test_infinite_never_expires() {
    let mut state = AppState::new();
    state.set_mode(TimerDuration::Infinite);
    assert!(!state.tick());
    assert_eq!(state.current_mode, TimerDuration::Infinite);
}

#[test]
fn test_progress_calculation() {
    let mut state = AppState::new();
    assert_eq!(state.progress(), 0.0);
    state.set_mode(TimerDuration::Infinite);
    assert_eq!(state.progress(), 1.0);
    state.set_mode(TimerDuration::Minutes(10));
    assert_eq!(state.progress(), 1.0);
    state.remaining_seconds = 300;
    assert!((state.progress() - 0.5).abs() < 0.001);
}

#[test]
fn test_right_click_toggle_semantics() {
    let mut state = AppState::new();
    assert_eq!(state.toggle_active(), TimerDuration::Minutes(15));
    assert_eq!(state.toggle_active(), TimerDuration::Off);
    assert_eq!(state.toggle_active(), TimerDuration::Minutes(15));
}

#[test]
fn test_zero_duration_is_normalized_to_off() {
    let mut state = AppState::new();
    state.set_mode(TimerDuration::Minutes(0));
    assert_eq!(state.current_mode, TimerDuration::Off);
    state.set_mode(TimerDuration::Hours(0));
    assert_eq!(state.current_mode, TimerDuration::Off);
}

#[test]
fn test_reset_countdown_restores_full_duration() {
    let mut state = AppState::new();
    state.set_mode(TimerDuration::Minutes(30));
    for _ in 0..120 {
        assert!(!state.tick());
    }
    assert_eq!(state.remaining_seconds, 30 * 60 - 120);

    state.reset_countdown();
    assert_eq!(state.remaining_seconds, 30 * 60);
    assert_eq!(state.initial_duration_seconds, 30 * 60);
    assert_eq!(state.progress(), 1.0);
}

#[test]
fn test_reset_countdown_does_not_change_infinite_or_off() {
    let mut state = AppState::new();
    state.set_mode(TimerDuration::Infinite);
    state.reset_countdown();
    assert_eq!(state.current_mode, TimerDuration::Infinite);
    assert_eq!(state.remaining_seconds, 0);

    state.set_mode(TimerDuration::Off);
    state.reset_countdown();
    assert_eq!(state.current_mode, TimerDuration::Off);
    assert_eq!(state.remaining_seconds, 0);
}

#[test]
fn test_expiry_leaves_wake_restore_candidate() {
    let mut state = AppState::new();
    state.set_mode(TimerDuration::Minutes(15));
    state.remember_mode();
    state.remaining_seconds = 1;
    assert!(state.tick());
    assert_eq!(state.current_mode, TimerDuration::Off);
    assert_eq!(state.wake_restore_mode(), Some(TimerDuration::Minutes(15)));
}

#[test]
fn test_user_turned_off_never_restores() {
    let mut state = AppState::new();
    state.set_mode(TimerDuration::Minutes(30));
    state.remember_mode();
    // Same row again turns it off: a user action, not an expiry.
    state.toggle_mode(TimerDuration::Minutes(30));
    state.remember_mode();
    assert_eq!(state.current_mode, TimerDuration::Off);
    assert_eq!(state.wake_restore_mode(), None);
}

#[test]
fn test_infinite_is_not_a_restore_candidate() {
    let mut state = AppState::new();
    state.set_mode(TimerDuration::Minutes(15));
    state.remember_mode();
    state.set_mode(TimerDuration::Infinite);
    state.remember_mode();
    assert_eq!(state.last_timed, Some(TimerDuration::Minutes(15)));
    assert_eq!(state.wake_restore_mode(), None);
}

#[test]
fn test_new_pick_clears_expiry_marker() {
    let mut state = AppState::new();
    state.set_mode(TimerDuration::Minutes(15));
    state.remember_mode();
    state.remaining_seconds = 1;
    assert!(state.tick());
    assert!(state.expired);
    state.set_mode(TimerDuration::Hours(2));
    state.remember_mode();
    assert_eq!(state.wake_restore_mode(), None);
    assert_eq!(state.last_timed, Some(TimerDuration::Hours(2)));
}

#[test]
fn test_menu_position_stays_inside_work_area() {
    use windows_sys::Win32::Foundation::RECT;
    let rect = |left, top, right, bottom| RECT {
        left,
        top,
        right,
        bottom,
    };
    let work = rect(0, 0, 2560, 1528);
    // Bottom taskbar: the menu floats above the icon.
    let icon = rect(2061, 1528, 2109, 1600);
    assert_eq!(
        crate::menu::menu_position(icon, work, 525, 600, 6),
        (1584, 922)
    );
    // Anchor below the work area: pulled up instead of hiding off-screen.
    let stray = rect(2061, 2290, 2109, 2400);
    assert_eq!(
        crate::menu::menu_position(stray, work, 525, 600, 6),
        (1584, 928)
    );
    // Top taskbar: no room above, so the menu opens below the icon.
    let top_icon = rect(2061, 0, 2109, 72);
    assert_eq!(
        crate::menu::menu_position(top_icon, rect(0, 72, 2560, 1600), 525, 600, 6),
        (1584, 78)
    );
}
