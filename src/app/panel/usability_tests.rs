use super::*;
use crate::intelligence::{
    recorder_control::RecorderStatus,
    storage::{self, Catalog, Session, Status},
};
use std::{
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetFocus, IsWindowEnabled, SetFocus, VK_DOWN, VK_TAB,
};

fn show(page: Page) -> Panel {
    let mut panel = Panel::new().unwrap();
    panel.populate(&Settings::default(), false);
    panel.navigate(theme::NAV + Page::ALL.iter().position(|p| *p == page).unwrap() as u16);
    unsafe {
        let _ = ShowWindow(panel.hwnd, SW_SHOWNOACTIVATE);
    }
    while overlay::pop().is_some() {}
    panel
}

fn fixture() -> Status {
    Status {
        catalog: Arc::new(Catalog {
            revision: 1,
            root: PathBuf::from("synthetic-ui-fixture-only"),
            sessions: (0..32)
                .map(|i| Session {
                    capture_id: format!("18f11405a8b93900-{i:04x}"),
                    root: PathBuf::from(format!(
                        "synthetic-ui-fixture-only/sessione-1797239740833-{i}.f1rie"
                    )),
                    created_unix_ms: 1_797_239_740_833,
                    duration_us: Some(1_000_000),
                    tracks: vec![],
                    game_modes: vec![],
                    sources: vec![],
                    algorithm: "synthetic UI fixture".into(),
                    frames: 6016,
                    laps: Some(0),
                    bytes: i * 1_048_576,
                    segments: 1,
                    complete: true,
                    verified: true,
                    protected: false,
                    protection_locked: false,
                    phase: Some(crate::intelligence::recorder_diagnostics::Phase::Saved),
                    dependencies: vec![],
                    files: vec![],
                    deletion_block: None,
                })
                .collect(),
            ..Default::default()
        }),
        ..Default::default()
    }
}

unsafe fn select_rows(panel: &Panel, indexes: &[usize], top: usize) {
    let list = panel.controls[&STORAGE_LIST];
    unsafe {
        SendMessageW(list, LB_SETSEL, Some(WPARAM(0)), Some(LPARAM(-1)));
        for &index in indexes {
            SendMessageW(
                list,
                LB_SETSEL,
                Some(WPARAM(1)),
                Some(LPARAM(index as isize)),
            );
        }
        SendMessageW(list, LB_SETCARETINDEX, Some(WPARAM(indexes[0])), None);
        SendMessageW(list, LB_SETANCHORINDEX, Some(WPARAM(indexes[0])), None);
        SendMessageW(list, LB_SETTOPINDEX, Some(WPARAM(top)), None);
    }
}

fn top_id(panel: &Panel) -> String {
    let top = unsafe { SendMessageW(panel.controls[&STORAGE_LIST], LB_GETTOPINDEX, None, None).0 };
    panel.storage_ids.borrow()[top as usize].clone()
}

fn rect(hwnd: HWND) -> RECT {
    let mut r = RECT::default();
    unsafe {
        GetWindowRect(hwnd, &mut r).unwrap();
    }
    r
}

#[test]
fn periodic_recorder_refresh_preserves_the_native_text_view() {
    let mut panel = Panel::new().unwrap();
    panel.populate(&Settings::default(), false);
    panel.show_recorder();
    unsafe {
        let _ = ShowWindow(panel.hwnd, SW_SHOWNOACTIVATE);
    }
    let mut status = crate::intelligence::recorder_control::RecorderStatus {
        capture_id: Some("18f11405a8b93900-4fd8".into()),
        ..Default::default()
    };
    panel.recorder_status(&status);
    let control = panel.controls[&REC_STATUS];
    unsafe {
        SendMessageW(control, EM_LINESCROLL, None, Some(LPARAM(3)));
        let before = SendMessageW(control, EM_GETFIRSTVISIBLELINE, None, None).0;
        assert!(before > 0);
        status.frames += 1;
        panel.recorder_status(&status);
        let after = SendMessageW(control, EM_GETFIRSTVISIBLELINE, None, None).0;
        println!("recorder refresh: first visible line {before} -> {after}");
        assert_eq!(
            after, before,
            "Periodic status refresh reset the reader's scroll"
        );
    }
}

#[test]
fn repeated_status_updates_preserve_each_scroll_view_and_selected_text() {
    let mut panel = show(Page::Storage);
    let mut status = fixture();
    let recorder = RecorderStatus::default();
    panel.storage_status(&status, 1, &recorder);
    panel.scroll(true, 5, 400);
    let offset = unsafe { GetScrollPos(panel.viewport, SB_VERT) };
    assert!(offset > 0);
    let footer = rect(panel.controls[&APPLY]);
    let navigation = rect(panel.controls[&theme::NAV]);
    let children: Vec<_> = panel.theme.children.iter().map(|c| c.0).collect();
    let text = (0..80)
        .map(|i| format!("Observed line {i}\r\n"))
        .collect::<String>();
    for id in [REC_STATUS, STORAGE_SUMMARY, STORAGE_DETAIL, DIAGNOSTICS] {
        panel.set(id, &text);
        let control = panel.controls[&id];
        unsafe {
            SendMessageW(control, EM_SETSEL, Some(WPARAM(10)), Some(LPARAM(20)));
            SendMessageW(control, EM_LINESCROLL, None, Some(LPARAM(20)));
            let first = SendMessageW(control, EM_GETFIRSTVISIBLELINE, None, None).0;
            assert!(first > 0);
            for tick in 0..200 {
                panel.set(id, &format!("{text}Changed telemetry counter: {tick}"));
                assert_eq!(
                    SendMessageW(control, EM_GETFIRSTVISIBLELINE, None, None).0,
                    first
                );
                assert_eq!(GetScrollPos(panel.viewport, SB_VERT), offset);
                let mut start = 0u32;
                let mut end = 0u32;
                SendMessageW(
                    control,
                    EM_GETSEL,
                    Some(WPARAM(&mut start as *mut _ as usize)),
                    Some(LPARAM(&mut end as *mut _ as isize)),
                );
                assert_eq!((start, end), (10, 20));
            }
        }
    }
    // Exercise the real status entry points, not only the text setter.
    for tick in 0..100 {
        status.result = Some(format!("Synthetic refresh {tick}"));
        panel.storage_status(&status, 1, &recorder);
        panel.recorder_status(&RecorderStatus {
            frames: tick,
            ..Default::default()
        });
        panel.session_status("Ready (synthetic UI callback)", 0.1, tick, "Test");
        assert_eq!(unsafe { GetScrollPos(panel.viewport, SB_VERT) }, offset);
    }
    assert_eq!(rect(panel.controls[&APPLY]), footer);
    assert_eq!(rect(panel.controls[&theme::NAV]), navigation);
    assert_eq!(
        panel.theme.children.iter().map(|c| c.0).collect::<Vec<_>>(),
        children
    );
    panel.navigate(theme::NAV);
    panel.navigate(theme::NAV + Page::ALL.iter().position(|p| *p == Page::Storage).unwrap() as u16);
    assert_eq!(unsafe { GetScrollPos(panel.viewport, SB_VERT) }, offset);
    panel.navigate(theme::NAV + Page::ALL.iter().position(|p| *p == Page::Storage).unwrap() as u16);
    assert_eq!(unsafe { GetScrollPos(panel.viewport, SB_VERT) }, offset);
    println!(
        "800 changing text refreshes + 100 status ticks: view, selection, HWNDs, footer and sidebar retained"
    );
}

#[test]
fn catalog_refresh_sort_protection_and_removal_preserve_identity_not_row_number() {
    let panel = show(Page::Storage);
    let mut status = fixture();
    let recorder = RecorderStatus::default();
    panel.storage_status(&status, 1, &recorder);
    unsafe {
        select_rows(&panel, &[10, 12], 8);
    }
    let selected = panel.storage_selection();
    let top = top_id(&panel);
    let caret = selected[0].clone();
    for revision in 2..40 {
        let catalog = Arc::make_mut(&mut status.catalog);
        catalog.revision = revision;
        catalog.sessions.rotate_left(7);
        panel.storage_status(&status, 1, &recorder);
        assert_eq!(panel.storage_selection(), selected);
        assert_eq!(top_id(&panel), top);
    }
    panel.select(STORAGE_SORT, 1);
    panel.storage_status(&status, 1, &recorder);
    assert!(same_ids(&panel.storage_selection(), &selected));
    assert_eq!(top_id(&panel), top);
    let list = panel.controls[&STORAGE_LIST];
    let caret_index = unsafe { SendMessageW(list, LB_GETCARETINDEX, None, None).0 };
    assert_eq!(panel.storage_ids.borrow()[caret_index as usize], caret);
    assert_ne!(caret_index, 10);
    let catalog = Arc::make_mut(&mut status.catalog);
    catalog.revision += 1;
    for row in &mut catalog.sessions {
        if selected.contains(&row.capture_id) {
            row.protected = true;
            row.deletion_block = Some("Protected dataset".into());
        }
    }
    panel.storage_status(&status, 1, &recorder);
    assert!(same_ids(&panel.storage_selection(), &selected));
    assert_eq!(top_id(&panel), top);
    assert!(!unsafe { IsWindowEnabled(panel.controls[&STORAGE_DELETE]) }.as_bool());
    assert!(unsafe { IsWindowEnabled(panel.controls[&STORAGE_PROTECT]) }.as_bool());
    unsafe {
        SendMessageW(panel.controls[&STORAGE_PROTECT], BM_CLICK, None, None);
    }
    assert!(matches!(
        overlay::pop(),
        Some(Action::Command(STORAGE_PROTECT))
    ));
    assert!(same_ids(&panel.storage_selection(), &selected));
    let catalog = Arc::make_mut(&mut status.catalog);
    catalog.revision += 1;
    catalog
        .sessions
        .retain(|row| !selected.contains(&row.capture_id));
    panel.storage_status(&status, 1, &recorder);
    assert!(
        panel.storage_selection().is_empty(),
        "A removed row must not select its replacement"
    );
    assert!(!unsafe { IsWindowEnabled(panel.controls[&STORAGE_PROTECT]) }.as_bool());
    unsafe {
        select_rows(&panel, &[2], 0);
    }
    Arc::make_mut(&mut status.catalog).root = PathBuf::from("another-synthetic-archive");
    panel.storage_status(&status, 1, &recorder);
    assert!(panel.storage_selection().is_empty());
    assert_eq!(
        unsafe { GetWindowLongPtrW(list, GWL_STYLE) as u32 & WS_HSCROLL.0 },
        0
    );
    println!(
        "38 inventory rebuilds, sort, Protect result, removal and archive change: exact Capture IDs retained or cleared"
    );
}

#[test]
fn native_mouse_keyboard_and_tab_select_distinct_similar_captures() {
    let mut panel = show(Page::Storage);
    panel.storage_status(&fixture(), 1, &RecorderStatus::default());
    let list = panel.controls[&STORAGE_LIST];
    unsafe {
        select_rows(&panel, &[0], 0);
        SendMessageW(list, WM_KEYDOWN, Some(WPARAM(VK_DOWN.0 as usize)), None);
        SendMessageW(list, WM_KEYUP, Some(WPARAM(VK_DOWN.0 as usize)), None);
        assert_eq!(
            panel.storage_selection(),
            vec![panel.storage_ids.borrow()[1].clone()]
        );
        let row_height = SendMessageW(list, LB_GETITEMHEIGHT, Some(WPARAM(0)), None).0 as i32;
        let point = LPARAM((12 | ((row_height * 2 + 12) << 16)) as isize);
        SendMessageW(
            list,
            WM_LBUTTONDOWN,
            Some(WPARAM(1)), // MK_LBUTTON
            Some(point),
        );
        SendMessageW(list, WM_LBUTTONUP, None, Some(point));
        assert_eq!(
            panel.storage_selection(),
            vec![panel.storage_ids.borrow()[2].clone()]
        );
        panel.navigate(
            theme::NAV
                + Page::ALL
                    .iter()
                    .position(|p| *p == Page::Connection)
                    .unwrap() as u16,
        );
        let _ = SetFocus(Some(panel.controls[&IP]));
        let message = MSG {
            hwnd: panel.controls[&IP],
            message: WM_KEYDOWN,
            wParam: WPARAM(VK_TAB.0 as usize),
            ..Default::default()
        };
        assert!(IsDialogMessageW(panel.hwnd, &message).as_bool());
        assert_eq!(GetFocus(), panel.controls[&PORT]);
        let mut client = RECT::default();
        GetClientRect(panel.viewport, &mut client).unwrap();
        let bounds = rect(panel.controls[&PORT]);
        let mut origin = POINT {
            x: bounds.left,
            y: bounds.top,
        };
        let _ = ScreenToClient(panel.viewport, &mut origin);
        assert!(origin.y >= 0 && origin.y + bounds.bottom - bounds.top <= client.bottom);
    }
}

#[test]
fn protecting_the_native_selection_updates_only_that_synthetic_dataset() {
    use crate::intelligence::{
        save_report,
        segmented::{RecordingOptions, SessionRecorder},
        synthetic,
    };
    let root = std::env::temp_dir().join(format!(
        "f1-ui-selection-{}-{}",
        std::process::id(),
        crate::runtime::unix_ms().unwrap()
    ));
    std::fs::create_dir(&root).unwrap();
    let mut files = Vec::new();
    for i in 0..3 {
        let path = root.join(format!("sessione-1797239740833-{i}.f1rie"));
        let mut writer = SessionRecorder::create(
            &path,
            RecordingOptions {
                min_free_bytes: 0,
                raw_udp: false,
                ..Default::default()
            },
            Default::default(),
        )
        .unwrap();
        writer.frame(&synthetic::session()[0]).unwrap();
        let (stats, manifest) = writer.finish_with_manifest(0, None).unwrap();
        save_report(&root.join(format!("sessione-1797239740833-{i}.f1rie.run.json")), &serde_json::json!({"capture_identity":{"capture_id":manifest.recording_id},"capture":stats,"synthetic_ui_test":true})).unwrap();
        files.push((path.clone(), std::fs::read(path).unwrap()));
    }
    let service = storage::Service::start(
        root.clone(),
        storage::Options {
            budget_bytes: None,
            reserve_bytes: 0,
        },
    )
    .unwrap();
    let handle = service.handle.clone();
    let wait = |revision| {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let status = handle.status();
            if status.catalog.revision > revision && !status.busy {
                break status;
            }
            assert!(
                Instant::now() < deadline,
                "Storage worker did not finish: {status:?}"
            );
            std::thread::sleep(Duration::from_millis(2));
        }
    };
    let before = wait(0);
    assert_eq!(before.catalog.sessions.len(), 3);
    let panel = show(Page::Storage);
    panel.storage_status(&before, 1, &RecorderStatus::default());
    unsafe {
        select_rows(&panel, &[1], 0);
    }
    let selected = panel.storage_selection();
    assert_eq!(selected.len(), 1);
    handle.protect(selected.clone()).unwrap(); // Same ID payload used by the existing UI command.
    let after = wait(before.catalog.revision);
    panel.storage_status(&after, 1, &RecorderStatus::default());
    assert_eq!(panel.storage_selection(), selected);
    for row in &after.catalog.sessions {
        assert_eq!(row.protected, selected.contains(&row.capture_id));
    }
    assert!(!unsafe { IsWindowEnabled(panel.controls[&STORAGE_DELETE]) }.as_bool());
    handle.preview(selected).unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let status = handle.status();
        if status
            .result
            .as_ref()
            .is_some_and(|s| s.contains("Protected"))
        {
            assert!(status.preview.is_none());
            break;
        }
        assert!(
            Instant::now() < deadline,
            "Protected selection was not rejected: {status:?}"
        );
        std::thread::sleep(Duration::from_millis(2));
    }
    for (path, original) in files {
        assert_eq!(std::fs::read(path).unwrap(), original);
    }
    drop(service);
    drop(panel);
    assert_eq!(root.parent(), Some(std::env::temp_dir().as_path()));
    std::fs::remove_dir_all(root).unwrap();
}

fn client_size(panel: &Panel, width: i32, height: i32) {
    unsafe {
        let style = WINDOW_STYLE(GetWindowLongPtrW(panel.hwnd, GWL_STYLE) as u32);
        let mut outer = RECT {
            right: width * panel.dpi as i32 / 96,
            bottom: height * panel.dpi as i32 / 96,
            ..Default::default()
        };
        AdjustWindowRectExForDpi(&mut outer, style, false, WS_EX_CONTROLPARENT, panel.dpi).unwrap();
        SetWindowPos(
            panel.hwnd,
            None,
            0,
            0,
            outer.right - outer.left,
            outer.bottom - outer.top,
            SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
        )
        .unwrap();
    }
}

#[test]
fn native_storage_rows_remain_readable_and_highlighted_at_windows_dpi_sizes() {
    let mut panel = show(Page::Storage);
    let mut status = fixture();
    let selected_id = status.catalog.sessions[10].capture_id.clone();
    let protected = &mut Arc::make_mut(&mut status.catalog).sessions[10];
    protected.protected = true;
    protected.deletion_block = Some("Protected dataset".into());
    panel.storage_status(&status, 1, &RecorderStatus::default());
    unsafe {
        select_rows(&panel, &[10], 8);
    }
    panel.storage_status(&status, 1, &RecorderStatus::default());
    for (width, height, dpi) in [
        (1180, 780, 96),
        (900, 720, 96),
        (540, 960, 96),
        (360, 640, 144),
        (1180, 780, 192),
    ] {
        panel.change_dpi(dpi, overlay::window_rect(panel.hwnd));
        client_size(&panel, width, height);
        assert_eq!(panel.storage_selection(), vec![selected_id.clone()]);
        let layout = panel.theme.layout.get();
        let list_y = layout.map((264, 484, 580, 66)).1 - layout.content_top;
        panel.scroll(
            true,
            5,
            (list_y * dpi as i32 / 96 - 24 * dpi as i32 / 96) as u16,
        );
        let list = panel.controls[&STORAGE_LIST];
        unsafe {
            let mut list_area = RECT::default();
            GetClientRect(list, &mut list_area).unwrap();
            assert_eq!(GetWindowLongPtrW(list, GWL_STYLE) as u32 & WS_HSCROLL.0, 0);
            let dc = CreateCompatibleDC(None);
            let old_font = SelectObject(dc, panel.theme.font().into());
            let mut extent = SIZE::default();
            assert!(
                GetTextExtentPoint32W(
                    dc,
                    &selected_id.encode_utf16().collect::<Vec<_>>(),
                    &mut extent
                )
                .as_bool()
            );
            assert!(
                extent.cx <= list_area.right - (20 * dpi / 96) as i32,
                "Capture ID clipped at {width}/{dpi}"
            );
            SelectObject(dc, old_font);
            let row_height = SendMessageW(list, LB_GETITEMHEIGHT, Some(WPARAM(0)), None).0 as i32;
            assert_eq!(row_height, (84 * dpi / 96) as i32);
            let screen = GetDC(None);
            let bitmap = CreateCompatibleBitmap(screen, list_area.right, row_height);
            ReleaseDC(None, screen);
            let old_bitmap = SelectObject(dc, bitmap.into());
            for (selected, expected) in [(false, 0x4e2c19), (true, 0xf5dd64)] {
                let item = windows::Win32::UI::Controls::DRAWITEMSTRUCT {
                    CtlType: windows::Win32::UI::Controls::ODT_LISTBOX,
                    CtlID: STORAGE_LIST as u32,
                    itemID: 10,
                    itemState: if selected {
                        windows::Win32::UI::Controls::ODS_SELECTED
                    } else {
                        Default::default()
                    },
                    hwndItem: list,
                    hDC: dc,
                    rcItem: RECT {
                        right: list_area.right,
                        bottom: row_height,
                        ..Default::default()
                    },
                    ..Default::default()
                };
                SendMessageW(
                    panel.viewport,
                    WM_DRAWITEM,
                    Some(WPARAM(STORAGE_LIST as usize)),
                    Some(LPARAM(&item as *const _ as isize)),
                );
                assert_eq!(
                    GetPixel(dc, 1, row_height / 2).0,
                    expected,
                    "Selected state lost its visible strip"
                );
            }
            SelectObject(dc, old_bitmap);
            let _ = DeleteObject(bitmap.into());
            let _ = DeleteDC(dc);
        }
        if let Ok(directory) = std::env::var("F1_UI_TEST_ARTIFACTS") {
            save_native_preview(
                &panel,
                &PathBuf::from(directory).join(format!("storage-{width}x{height}-{dpi}dpi.bmp")),
            );
        }
    }
}

fn save_native_preview(panel: &Panel, path: &std::path::Path) {
    unsafe {
        let mut area = RECT::default();
        GetClientRect(panel.hwnd, &mut area).unwrap();
        let screen = GetDC(None);
        let dc = CreateCompatibleDC(Some(screen));
        let bitmap = CreateCompatibleBitmap(screen, area.right, area.bottom);
        let old = SelectObject(dc, bitmap.into());
        // Compose in client coordinates. DefWindowProc(WM_PRINT) otherwise adds the
        // root's titlebar offset to children even when PRF_NONCLIENT is omitted.
        SendMessageW(
            panel.hwnd,
            WM_PRINTCLIENT,
            Some(WPARAM(dc.0 as usize)),
            None,
        );
        let mut child = GetWindow(panel.hwnd, GW_CHILD).ok();
        while let Some(window) = child {
            if GetWindowLongPtrW(window, GWL_STYLE) as u32 & WS_VISIBLE.0 != 0 {
                let bounds = rect(window);
                let mut origin = POINT {
                    x: bounds.left,
                    y: bounds.top,
                };
                let _ = ScreenToClient(panel.hwnd, &mut origin);
                let saved = SaveDC(dc);
                assert!(SetViewportOrgEx(dc, origin.x, origin.y, None).as_bool());
                IntersectClipRect(
                    dc,
                    0,
                    0,
                    bounds.right - bounds.left,
                    bounds.bottom - bounds.top,
                );
                SendMessageW(
                    window,
                    WM_PRINT,
                    Some(WPARAM(dc.0 as usize)),
                    Some(LPARAM(
                        (PRF_CLIENT | PRF_CHILDREN | PRF_ERASEBKGND | PRF_NONCLIENT) as isize,
                    )),
                );
                let _ = RestoreDC(dc, saved);
            }
            child = GetWindow(window, GW_HWNDNEXT).ok();
        }
        SelectObject(dc, old);
        let mut info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: area.right,
                biHeight: area.bottom,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut pixels = vec![0u8; (area.right * area.bottom * 4) as usize];
        assert_eq!(
            GetDIBits(
                dc,
                bitmap,
                0,
                area.bottom as u32,
                Some(pixels.as_mut_ptr() as *mut _),
                &mut info,
                DIB_RGB_COLORS
            ),
            area.bottom
        );
        let mut bytes = b"BM".to_vec();
        bytes.extend(((54 + pixels.len()) as u32).to_le_bytes());
        bytes.extend([0; 4]);
        bytes.extend(54u32.to_le_bytes());
        bytes.extend(40u32.to_le_bytes());
        bytes.extend(area.right.to_le_bytes());
        bytes.extend(area.bottom.to_le_bytes());
        bytes.extend(1u16.to_le_bytes());
        bytes.extend(32u16.to_le_bytes());
        bytes.extend([0; 24]);
        bytes.extend(pixels);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
        let _ = DeleteObject(bitmap.into());
        let _ = DeleteDC(dc);
        ReleaseDC(None, screen);
    }
}
