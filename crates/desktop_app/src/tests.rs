#[cfg(any(target_os = "macos", target_os = "linux"))]
use super::guard_tmux_startup;
use super::{
    DeepLinkArgument, DeepLinkRoute, MIN_WINDOW_HEIGHT, MIN_WINDOW_WIDTH, StartupArguments,
    absorb_pending_open_urls, focus_or_open_main_window, fold_startup_new_tab_into_working_dir,
    handle_open_urls_with_main_window, normalized_startup_window_size, parse_startup_arguments,
    preferred_first_window_size, reopen_if_no_windows,
};
#[cfg(target_os = "windows")]
use super::{
    LEGACY_DEFAULT_WINDOW_HEIGHT, LEGACY_DEFAULT_WINDOW_WIDTH, WINDOWS_DEFAULT_WINDOW_HEIGHT,
    WINDOWS_DEFAULT_WINDOW_WIDTH, should_apply_windows_startup_resize,
};
use crate::app_actions;
use crate::config::AppConfig;
use crate::deeplink::NewTabDeepLink;
use gpui_kit::{
    App, AppContext, Context, IntoElement, Render, TestAppContext, Window, WindowOptions, div, px,
    size,
};
use std::cell::RefCell;

struct ReopenTestView;

impl Render for ReopenTestView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

fn open_test_window(cx: &mut App) {
    cx.open_window(WindowOptions::default(), |_window, cx| {
        cx.new(|_cx| ReopenTestView)
    })
    .expect("test window should open");
}

#[test]
fn startup_arguments_parse_positional_working_directory() {
    let parsed = parse_startup_arguments(["/tmp/project"]);
    assert_eq!(parsed.working_dir.as_deref(), Some("/tmp/project"));
    assert!(parsed.deeplinks.is_empty());
}

#[test]
fn startup_arguments_parse_working_directory_flag() {
    let parsed = parse_startup_arguments(["--working-directory", "/tmp/project"]);
    assert_eq!(parsed.working_dir.as_deref(), Some("/tmp/project"));
}

#[test]
fn windows_working_directories_from_explorer_are_repaired() {
    for (raw, expected) in [
        (r#"C:""#, r"C:\"),
        (r"C:\\.", r"C:\"),
        (r"C:\.", r"C:\"),
        (r"D:", r"D:\"),
        (r"C:\Users\me\project\.", r"C:\Users\me\project"),
        (r"C:\Users\me\project", r"C:\Users\me\project"),
        (r"\\server\share\.", r"\\server\share"),
        (".", "."),
    ] {
        assert_eq!(super::normalize_windows_working_dir(raw), expected, "{raw}");
    }
}

#[cfg(target_os = "windows")]
#[test]
fn startup_arguments_repair_explorer_drive_roots() {
    let parsed = parse_startup_arguments(["--working-directory", r#"C:""#]);
    assert_eq!(parsed.working_dir.as_deref(), Some(r"C:\"));
    let parsed = parse_startup_arguments(["--working-directory", r"E:\\."]);
    assert_eq!(parsed.working_dir.as_deref(), Some(r"E:\"));
}

#[test]
fn jump_list_new_window_task_requests_a_window() {
    let parsed = parse_startup_arguments(["--dock-action", "0"]);
    assert_eq!(parsed.launch_target, super::LaunchTarget::Window);
    assert_eq!(parsed.working_dir, None);
    let parsed = parse_startup_arguments(["--dock-action", "7"]);
    assert_eq!(parsed, StartupArguments::default());
}

#[test]
fn startup_arguments_keep_deeplinks() {
    let parsed = parse_startup_arguments(["termy://new?dir=%2Ftmp%2Fproject"]);
    assert_eq!(parsed.working_dir, None);
    assert_eq!(parsed.deeplinks, vec!["termy://new?dir=%2Ftmp%2Fproject"]);
}

#[test]
fn startup_window_deeplink_uses_initial_window_but_pending_requests_are_retained() {
    let mut startup = parse_startup_arguments(["termy://window?dir=%2Ftmp%2Fproject"]);
    super::fold_startup_window_deeplink(&mut startup);
    assert_eq!(startup.working_dir.as_deref(), Some("/tmp/project"));
    assert!(startup.deeplinks.is_empty());
    absorb_pending_open_urls(&mut startup, vec!["termy://window".into()]);
    assert_eq!(startup.deeplinks, vec!["termy://window"]);
}

#[gpui_kit::test]
fn linux_launch_handoffs_open_independent_windows(cx: &mut TestAppContext) {
    let home = tempfile::tempdir().expect("instance home");
    let super::instance::InstanceClaim::Primary(guard) =
        super::instance::claim_or_forward_in(home.path(), &[]).expect("primary claim")
    else {
        panic!("expected primary instance");
    };
    let (tx, rx) = flume::unbounded();
    super::instance::spawn_listener(guard, tx);
    cx.update(open_test_window);
    for args in [vec![], vec!["--working-directory", "/tmp/another project"]] {
        let startup = parse_startup_arguments(args);
        let urls = super::instance::urls_to_forward_for_platform(
            &startup,
            super::instance::PlainLaunch::NewWindow,
        );
        assert!(matches!(
            super::instance::claim_or_forward_in(home.path(), &urls).unwrap(),
            super::instance::InstanceClaim::Forwarded
        ));
        let forwarded = rx.recv_timeout(std::time::Duration::from_secs(2)).unwrap();
        cx.update(|app| {
            handle_open_urls_with_main_window::<ReopenTestView>(
                app,
                &forwarded,
                |_| panic!("new-window requests must not reuse an existing window"),
                |app, route, argument| {
                    assert_eq!(route, DeepLinkRoute::NewWindow);
                    if let Some(dir) = &startup.working_dir {
                        assert_eq!(
                            argument,
                            Some(DeepLinkArgument::NewTab(NewTabDeepLink {
                                command: None,
                                dir: Some(dir.clone()),
                            }))
                        );
                    }
                    open_test_window(app);
                    Ok(())
                },
            );
        });
    }
    assert_eq!(cx.windows().len(), 3);
    let closing = cx.windows()[0];
    cx.update(|app| app_actions::close_terminal_window::<ReopenTestView>(closing, app));
    assert_eq!(cx.windows().len(), 2);
    assert!(!cx.windows().contains(&closing));
}

#[test]
fn fold_single_new_tab_deeplink_into_first_window_working_dir() {
    let mut startup = parse_startup_arguments(["termy://new?dir=%2Ftmp%2Fproject"]);
    fold_startup_new_tab_into_working_dir(&mut startup);
    assert_eq!(startup.working_dir.as_deref(), Some("/tmp/project"));
    assert!(startup.deeplinks.is_empty());
}

#[test]
fn fold_leaves_settings_deeplinks_for_later_dispatch() {
    let mut startup = parse_startup_arguments(["termy://settings"]);
    fold_startup_new_tab_into_working_dir(&mut startup);
    assert_eq!(startup.working_dir, None);
    assert_eq!(startup.deeplinks, vec!["termy://settings"]);
}

#[cfg(unix)]
#[test]
fn absorb_open_urls_uses_the_first_folder_as_working_dir() {
    let mut startup = StartupArguments::default();
    absorb_pending_open_urls(
        &mut startup,
        vec![
            "file:///tmp/first".to_string(),
            "file:///tmp/second".to_string(),
        ],
    );
    assert_eq!(startup.working_dir.as_deref(), Some("/tmp/first"));
    assert_eq!(
        startup.deeplinks,
        vec!["termy://new?dir=%2Ftmp%2Fsecond".to_string()]
    );
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn tmux_startup_guard_falls_back_to_native_when_binary_is_missing() {
    let mut config = AppConfig {
        tmux_enabled: true,
        tmux_binary: "/termy-test-bin/tmux-does-not-exist".to_string(),
        ..AppConfig::default()
    };

    let warning = guard_tmux_startup(&mut config).expect("missing tmux should be guarded");

    assert!(!config.tmux_enabled);
    assert!(warning.contains("starting in native mode"));
    assert!(warning.contains("tmux preflight failed"));
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn tmux_startup_guard_falls_back_in_bare_environment() {
    let mut config = AppConfig {
        tmux_enabled: true,
        tmux_binary: "tmux".to_string(),
        tmux_command_prefix: Some("env PATH=/termy-test-bin".to_string()),
        ..AppConfig::default()
    };

    let warning = guard_tmux_startup(&mut config).expect("bare PATH should not contain tmux");

    assert!(!config.tmux_enabled);
    assert!(warning.contains("starting in native mode"));
}

#[gpui_kit::test]
fn reopen_if_no_windows_opens_a_window(cx: &mut TestAppContext) {
    assert!(cx.windows().is_empty(), "expected no windows at test start");

    let reopened = cx.update(|app| reopen_if_no_windows(app, open_test_window));

    assert!(
        reopened,
        "expected reopen hook to run when no windows exist"
    );
    assert_eq!(cx.windows().len(), 1);
}

#[gpui_kit::test]
fn reopen_if_no_windows_does_not_open_when_window_exists(cx: &mut TestAppContext) {
    cx.update(open_test_window);
    assert_eq!(cx.windows().len(), 1);

    let reopened = cx.update(|app| reopen_if_no_windows(app, open_test_window));

    assert!(
        !reopened,
        "expected reopen hook to be skipped when a window already exists"
    );
    assert_eq!(cx.windows().len(), 1);
}

#[gpui_kit::test]
fn focus_or_open_main_window_opens_when_missing(cx: &mut TestAppContext) {
    assert_eq!(cx.windows().len(), 0);

    let opened =
        cx.update(|app| focus_or_open_main_window::<ReopenTestView>(app, open_test_window));

    assert!(opened, "expected missing window to be opened");
    assert_eq!(cx.windows().len(), 1);
}

#[gpui_kit::test]
fn focus_or_open_main_window_reuses_existing_window(cx: &mut TestAppContext) {
    cx.update(open_test_window);
    assert_eq!(cx.windows().len(), 1);

    let opened =
        cx.update(|app| focus_or_open_main_window::<ReopenTestView>(app, open_test_window));

    assert!(
        !opened,
        "expected existing main window to be reused without opening another"
    );
    assert_eq!(cx.windows().len(), 1);
}

#[gpui_kit::test]
fn handle_open_urls_opens_window_before_dispatch(cx: &mut TestAppContext) {
    let handled = RefCell::new(Vec::new());

    cx.update(|app| {
        handle_open_urls_with_main_window::<ReopenTestView>(
            app,
            &[String::from("termy://settings")],
            open_test_window,
            |_, route, route_argument| {
                handled.borrow_mut().push((route, route_argument));
                Ok(())
            },
        );
    });

    assert_eq!(cx.windows().len(), 1);
    assert_eq!(*handled.borrow(), vec![(DeepLinkRoute::Settings, None)]);
}

#[gpui_kit::test]
fn bare_deeplink_opens_window_without_error_route(cx: &mut TestAppContext) {
    let handled = RefCell::new(Vec::new());

    cx.update(|app| {
        handle_open_urls_with_main_window::<ReopenTestView>(
            app,
            &[String::from("termy://")],
            open_test_window,
            |_, route, route_argument| {
                handled.borrow_mut().push((route, route_argument));
                Ok(())
            },
        );
    });

    assert_eq!(cx.windows().len(), 1);
    assert_eq!(*handled.borrow(), vec![(DeepLinkRoute::Activate, None)]);
}

#[cfg(unix)]
#[gpui_kit::test]
fn folder_open_target_dispatches_a_new_tab(cx: &mut TestAppContext) {
    let handled = RefCell::new(Vec::new());

    cx.update(|app| {
        handle_open_urls_with_main_window::<ReopenTestView>(
            app,
            &[String::from("file:///tmp/demo")],
            open_test_window,
            |_, route, route_argument| {
                handled.borrow_mut().push((route, route_argument));
                Ok(())
            },
        );
    });

    assert_eq!(cx.windows().len(), 1);
    assert_eq!(
        *handled.borrow(),
        vec![(
            DeepLinkRoute::NewTab,
            Some(DeepLinkArgument::NewTab(NewTabDeepLink {
                command: None,
                dir: Some("/tmp/demo".to_string()),
            }))
        )]
    );
}

#[cfg(target_os = "macos")]
#[gpui_kit::test]
fn finder_service_reuses_open_window_for_selected_folders(cx: &mut TestAppContext) {
    let handled = RefCell::new(Vec::new());
    let directory = "/tmp/it's a folder & another";
    let url = url::Url::from_directory_path(directory)
        .unwrap()
        .to_string();

    cx.update(|app| {
        open_test_window(app);
        handle_open_urls_with_main_window::<ReopenTestView>(
            app,
            &[url.clone(), url],
            |_| panic!("Finder should reuse the existing main window"),
            |_, route, argument| {
                handled.borrow_mut().push((route, argument));
                Ok(())
            },
        );
    });

    assert_eq!(cx.windows().len(), 1);
    let expected = (
        DeepLinkRoute::NewTab,
        Some(DeepLinkArgument::NewTab(NewTabDeepLink {
            command: None,
            dir: Some(format!("{directory}/")),
        })),
    );
    assert_eq!(*handled.borrow(), vec![expected.clone(), expected]);
}

#[gpui_kit::test]
fn new_tab_deeplink_passes_route_without_argument(cx: &mut TestAppContext) {
    let handled = RefCell::new(Vec::new());

    cx.update(|app| {
        handle_open_urls_with_main_window::<ReopenTestView>(
            app,
            &[String::from("termy://new")],
            open_test_window,
            |_, route, route_argument| {
                handled.borrow_mut().push((route, route_argument));
                Ok(())
            },
        );
    });

    assert_eq!(cx.windows().len(), 1);
    assert_eq!(*handled.borrow(), vec![(DeepLinkRoute::NewTab, None)]);
}

#[test]
fn a_stock_window_opens_wide_and_a_custom_size_is_kept() {
    assert_eq!(
        preferred_first_window_size(1280.0, 820.0, 3440.0, 1440.0),
        (3392.0, 1392.0)
    );
    assert_eq!(
        preferred_first_window_size(1280.0, 820.0, 1920.0, 1080.0),
        (1872.0, 1032.0)
    );
    assert_eq!(
        preferred_first_window_size(1600.0, 900.0, 3440.0, 1440.0),
        (1600.0, 900.0)
    );
}

#[test]
fn normalized_startup_window_size_uses_default_config_values() {
    let config = AppConfig::default();

    assert_eq!(
        normalized_startup_window_size(&config),
        size(px(1280.0), px(820.0))
    );
}

#[test]
fn normalized_startup_window_size_clamps_to_minimums() {
    let config = AppConfig {
        window_width: 100.0,
        window_height: 200.0,
        ..AppConfig::default()
    };

    assert_eq!(
        normalized_startup_window_size(&config),
        size(px(MIN_WINDOW_WIDTH), px(MIN_WINDOW_HEIGHT))
    );
}

#[cfg(target_os = "windows")]
#[test]
fn normalized_startup_window_size_migrates_legacy_windows_default() {
    let config = AppConfig {
        window_width: LEGACY_DEFAULT_WINDOW_WIDTH,
        window_height: LEGACY_DEFAULT_WINDOW_HEIGHT,
        ..AppConfig::default()
    };

    assert_eq!(
        normalized_startup_window_size(&config),
        size(
            px(WINDOWS_DEFAULT_WINDOW_WIDTH),
            px(WINDOWS_DEFAULT_WINDOW_HEIGHT)
        )
    );
}

#[cfg(target_os = "windows")]
#[test]
fn windows_startup_resize_correction_skips_matching_sizes() {
    let target = size(px(1280.0), px(820.0));

    assert!(!should_apply_windows_startup_resize(target, target));
}

#[cfg(target_os = "windows")]
#[test]
fn windows_startup_resize_correction_detects_size_mismatch() {
    let current = size(px(900.0), px(700.0));
    let target = size(px(1280.0), px(820.0));

    assert!(should_apply_windows_startup_resize(current, target));
}

#[gpui_kit::test]
fn new_tab_deeplink_ignores_optional_command(cx: &mut TestAppContext) {
    let handled = RefCell::new(Vec::new());

    cx.update(|app| {
        handle_open_urls_with_main_window::<ReopenTestView>(
            app,
            &[String::from("termy://new?cmd=git%20status")],
            open_test_window,
            |_, route, route_argument| {
                handled.borrow_mut().push((route, route_argument));
                Ok(())
            },
        );
    });

    assert_eq!(cx.windows().len(), 1);
    assert_eq!(*handled.borrow(), vec![(DeepLinkRoute::NewTab, None)]);
}

#[gpui_kit::test]
fn new_tab_deeplink_ignores_optional_command_and_passes_dir(cx: &mut TestAppContext) {
    let handled = RefCell::new(Vec::new());

    cx.update(|app| {
        handle_open_urls_with_main_window::<ReopenTestView>(
            app,
            &[String::from(
                "termy://new?cmd=git%20status&dir=%2Ftmp%2Fdemo",
            )],
            open_test_window,
            |_, route, route_argument| {
                handled.borrow_mut().push((route, route_argument));
                Ok(())
            },
        );
    });

    assert_eq!(cx.windows().len(), 1);
    assert_eq!(
        *handled.borrow(),
        vec![(
            DeepLinkRoute::NewTab,
            Some(DeepLinkArgument::NewTab(NewTabDeepLink {
                command: None,
                dir: Some("/tmp/demo".to_string()),
            }))
        )]
    );
}

#[gpui_kit::test]
fn settings_deeplink_reuses_existing_settings_window(cx: &mut TestAppContext) {
    cx.update(|app| {
        app_actions::open_settings_window(app).expect("settings window should open");
        handle_open_urls_with_main_window::<ReopenTestView>(
            app,
            &[String::from("termy://settings")],
            open_test_window,
            super::dispatch_deeplink,
        );
    });

    let settings_count = cx
        .windows()
        .into_iter()
        .filter(|handle| {
            handle
                .downcast::<crate::settings_view::SettingsWindow>()
                .is_some()
        })
        .count();

    assert_eq!(settings_count, 1);
}
