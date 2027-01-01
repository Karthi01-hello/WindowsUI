#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(not(windows))]
fn main() {
    eprintln!("Windows UI Taskbar can only run on Windows.");
}

#[cfg(windows)]
mod app {
    use std::ffi::c_void;
    use std::iter::once;
    use std::mem::zeroed;
    use std::ptr::{null, null_mut};
    use std::sync::atomic::{AtomicI32, Ordering};

    type Handle = *mut c_void;
    type Hwnd = Handle;
    type Hinstance = Handle;
    type Hdc = Handle;
    type Hbrush = Handle;
    type Hfont = Handle;
    type Hgdiobj = Handle;
    type Lresult = isize;
    type Wndproc = unsafe extern "system" fn(Hwnd, u32, usize, isize) -> Lresult;

    const CLASS_NAME: &str = "WindowsUiTaskbarWindow";
    const WINDOW_TITLE: &str = "Windows UI Taskbar";
    const FALLBACK_HEIGHT: i32 = 56;
    const START_ID: i32 = -2;
    const EXIT_ID: i32 = 4;

    const WS_POPUP: u32 = 0x8000_0000;
    const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;
    const WS_EX_TOPMOST: u32 = 0x0000_0008;
    const SW_SHOWNORMAL: i32 = 1;
    const SM_CXSCREEN: i32 = 0;
    const SM_CYSCREEN: i32 = 1;
    const WM_CREATE: u32 = 0x0001;
    const WM_DESTROY: u32 = 0x0002;
    const WM_CLOSE: u32 = 0x0010;
    const WM_PAINT: u32 = 0x000F;
    const WM_ERASEBKGND: u32 = 0x0014;
    const WM_TIMER: u32 = 0x0113;
    const WM_HOTKEY: u32 = 0x0312;
    const WM_MOUSEMOVE: u32 = 0x0200;
    const WM_LBUTTONUP: u32 = 0x0202;
    const WM_MOUSELEAVE: u32 = 0x02A3;
    const TME_LEAVE: u32 = 0x0000_0002;
    const MOD_ALT: u32 = 0x0001;
    const MOD_CONTROL: u32 = 0x0002;
    const VK_LWIN: u8 = 0x5B;
    const KEYEVENTF_KEYUP: u32 = 0x0002;
    const HOTKEY_ID: i32 = 1;
    const TIMER_ID: usize = 1;
    const TRANSPARENT: i32 = 1;
    const DT_LEFT: u32 = 0x0000;
    const DT_CENTER: u32 = 0x0001;
    const DT_VCENTER: u32 = 0x0004;
    const DT_SINGLELINE: u32 = 0x0020;
    const FW_NORMAL: i32 = 400;
    const FW_SEMIBOLD: i32 = 600;
    const PS_NULL: i32 = 5;

    const COLOR_BG: u32 = rgb(23, 27, 36);
    const COLOR_CARD: u32 = rgb(37, 44, 58);
    const COLOR_CARD_HOVER: u32 = rgb(51, 61, 79);
    const COLOR_ACCENT: u32 = rgb(112, 163, 255);
    const COLOR_TEXT: u32 = rgb(244, 247, 252);
    const COLOR_MUTED: u32 = rgb(151, 164, 183);
    const COLOR_LINE: u32 = rgb(52, 61, 76);

    static HOVERED_ITEM: AtomicI32 = AtomicI32::new(0);
    static BAR_HEIGHT: AtomicI32 = AtomicI32::new(FALLBACK_HEIGHT);

    const fn rgb(red: u32, green: u32, blue: u32) -> u32 {
        red | (green << 8) | (blue << 16)
    }

    #[repr(C)]
    struct WndClassW {
        style: u32,
        wnd_proc: Option<Wndproc>,
        class_extra: i32,
        window_extra: i32,
        instance: Hinstance,
        icon: Handle,
        cursor: Handle,
        background: Hbrush,
        menu_name: *const u16,
        class_name: *const u16,
    }

    #[repr(C)]
    struct Point {
        x: i32,
        y: i32,
    }

    #[repr(C)]
    struct Rect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }

    #[repr(C)]
    struct PaintStruct {
        dc: Hdc,
        erase: i32,
        paint: Rect,
        restore: i32,
        incremental_update: i32,
        reserved: [u8; 32],
    }

    #[repr(C)]
    struct Message {
        hwnd: Hwnd,
        message: u32,
        w_param: usize,
        l_param: isize,
        time: u32,
        point: Point,
        private: u32,
    }

    #[repr(C)]
    struct TrackMouseEventData {
        size: u32,
        flags: u32,
        hwnd: Hwnd,
        hover_time: u32,
    }

    #[repr(C)]
    struct SystemTime {
        year: u16,
        month: u16,
        day_of_week: u16,
        day: u16,
        hour: u16,
        minute: u16,
        second: u16,
        milliseconds: u16,
    }

    #[link(name = "user32")]
    extern "system" {
        fn RegisterClassW(class: *const WndClassW) -> u16;
        fn CreateWindowExW(
            ex_style: u32,
            class_name: *const u16,
            window_name: *const u16,
            style: u32,
            x: i32,
            y: i32,
            width: i32,
            height: i32,
            parent: Hwnd,
            menu: Handle,
            instance: Hinstance,
            param: *mut c_void,
        ) -> Hwnd;
        fn DefWindowProcW(hwnd: Hwnd, message: u32, w_param: usize, l_param: isize) -> Lresult;
        fn ShowWindow(hwnd: Hwnd, command: i32) -> i32;
        fn UpdateWindow(hwnd: Hwnd) -> i32;
        fn GetMessageW(message: *mut Message, hwnd: Hwnd, min: u32, max: u32) -> i32;
        fn TranslateMessage(message: *const Message) -> i32;
        fn DispatchMessageW(message: *const Message) -> Lresult;
        fn PostQuitMessage(exit_code: i32);
        fn DestroyWindow(hwnd: Hwnd) -> i32;
        fn GetSystemMetrics(index: i32) -> i32;
        fn GetClientRect(hwnd: Hwnd, rect: *mut Rect) -> i32;
        fn FindWindowW(class_name: *const u16, window_name: *const u16) -> Hwnd;
        fn GetWindowRect(hwnd: Hwnd, rect: *mut Rect) -> i32;
        fn InvalidateRect(hwnd: Hwnd, rect: *const Rect, erase: i32) -> i32;
        fn BeginPaint(hwnd: Hwnd, paint: *mut PaintStruct) -> Hdc;
        fn EndPaint(hwnd: Hwnd, paint: *const PaintStruct) -> i32;
        fn FillRect(dc: Hdc, rect: *const Rect, brush: Hbrush) -> i32;
        fn DrawTextW(dc: Hdc, text: *const u16, count: i32, rect: *mut Rect, format: u32) -> i32;
        fn TrackMouseEvent(event: *mut TrackMouseEventData) -> i32;
        fn RegisterHotKey(hwnd: Hwnd, id: i32, modifiers: u32, key: u32) -> i32;
        fn UnregisterHotKey(hwnd: Hwnd, id: i32) -> i32;
        fn SetTimer(hwnd: Hwnd, id: usize, interval: u32, callback: Handle) -> usize;
        fn KillTimer(hwnd: Hwnd, id: usize) -> i32;
        fn MessageBoxW(hwnd: Hwnd, text: *const u16, caption: *const u16, kind: u32) -> i32;
        fn keybd_event(key: u8, scan: u8, flags: u32, extra_info: usize);
    }

    #[link(name = "gdi32")]
    extern "system" {
        fn CreateSolidBrush(color: u32) -> Hbrush;
        fn CreatePen(style: i32, width: i32, color: u32) -> Handle;
        fn RoundRect(dc: Hdc, left: i32, top: i32, right: i32, bottom: i32, ellipse_x: i32, ellipse_y: i32) -> i32;
        fn Ellipse(dc: Hdc, left: i32, top: i32, right: i32, bottom: i32) -> i32;
        fn CreateFontW(
            height: i32,
            width: i32,
            escapement: i32,
            orientation: i32,
            weight: i32,
            italic: u32,
            underline: u32,
            strike_out: u32,
            charset: u32,
            output_precision: u32,
            clip_precision: u32,
            quality: u32,
            pitch_and_family: u32,
            face: *const u16,
        ) -> Hfont;
        fn SelectObject(dc: Hdc, object: Hgdiobj) -> Hgdiobj;
        fn DeleteObject(object: Hgdiobj) -> i32;
        fn SetTextColor(dc: Hdc, color: u32) -> u32;
        fn SetBkMode(dc: Hdc, mode: i32) -> i32;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetModuleHandleW(module_name: *const u16) -> Hinstance;
        fn GetLocalTime(time: *mut SystemTime);
    }

    #[link(name = "shell32")]
    extern "system" {
        fn ShellExecuteW(
            hwnd: Hwnd,
            operation: *const u16,
            file: *const u16,
            parameters: *const u16,
            directory: *const u16,
            show_command: i32,
        ) -> Handle;
    }

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(once(0)).collect()
    }

    fn show_error(message: &str) {
        let text = wide(message);
        let title = wide(WINDOW_TITLE);
        unsafe {
            MessageBoxW(null_mut(), text.as_ptr(), title.as_ptr(), 0x10);
        }
    }

    fn launch(target: &str) {
        let verb = wide("open");
        let target = wide(target);
        let result = unsafe {
            ShellExecuteW(
                null_mut(),
                verb.as_ptr(),
                target.as_ptr(),
                null(),
                null(),
                1,
            ) as isize
        };
        if result <= 32 {
            show_error("Windows could not open that shortcut.");
        }
    }

    fn start_rect(height: i32) -> Rect {
        let top = (height - 36) / 2;
        Rect {
            left: 16,
            top,
            right: 132,
            bottom: top + 36,
        }
    }

    fn action_rect(index: i32, width: i32, height: i32) -> Rect {
        let item_width = ((width - 164 - 240 - 16) / 3).clamp(64, 140);
        let top = (height - 36) / 2;
        let left = 164 + index * (item_width + 8);
        Rect {
            left,
            top,
            right: left + item_width,
            bottom: top + 36,
        }
    }

    fn exit_rect(width: i32, height: i32) -> Rect {
        let top = (height - 36) / 2;
        Rect {
            left: width - 104,
            top,
            right: width - 16,
            bottom: top + 36,
        }
    }

    fn contains(rect: &Rect, x: i32, y: i32) -> bool {
        x >= rect.left && x < rect.right && y >= rect.top && y < rect.bottom
    }

    fn signed_low(value: isize) -> i32 {
        (value as u16 as i16) as i32
    }

    fn signed_high(value: isize) -> i32 {
        ((value >> 16) as u16 as i16) as i32
    }

    unsafe fn draw_round_rect(dc: Hdc, rect: &Rect, color: u32, radius: i32) {
        let brush = CreateSolidBrush(color);
        let pen = CreatePen(PS_NULL, 0, 0);
        let old_brush = SelectObject(dc, brush);
        let old_pen = SelectObject(dc, pen);
        RoundRect(
            dc,
            rect.left,
            rect.top,
            rect.right,
            rect.bottom,
            radius,
            radius,
        );
        SelectObject(dc, old_brush);
        SelectObject(dc, old_pen);
        DeleteObject(brush);
        DeleteObject(pen);
    }

    unsafe fn draw_circle(dc: Hdc, rect: &Rect, color: u32) {
        let brush = CreateSolidBrush(color);
        let pen = CreatePen(PS_NULL, 0, 0);
        let old_brush = SelectObject(dc, brush);
        let old_pen = SelectObject(dc, pen);
        Ellipse(dc, rect.left, rect.top, rect.right, rect.bottom);
        SelectObject(dc, old_brush);
        SelectObject(dc, old_pen);
        DeleteObject(brush);
        DeleteObject(pen);
    }

    unsafe fn draw_text(
        dc: Hdc,
        text: &str,
        rect: Rect,
        height: i32,
        weight: i32,
        color: u32,
        alignment: u32,
    ) {
        let face = wide("Segoe UI");
        let font = CreateFontW(
            height,
            0,
            0,
            0,
            weight,
            0,
            0,
            0,
            1,
            0,
            0,
            5,
            0,
            face.as_ptr(),
        );
        let old_font = SelectObject(dc, font);
        SetBkMode(dc, TRANSPARENT);
        SetTextColor(dc, color);
        let text = wide(text);
        let mut rect = rect;
        DrawTextW(
            dc,
            text.as_ptr(),
            -1,
            &mut rect,
            alignment | DT_VCENTER | DT_SINGLELINE,
        );
        SelectObject(dc, old_font);
        DeleteObject(font);
    }

    unsafe fn draw_bar(hwnd: Hwnd) {
        let mut paint: PaintStruct = zeroed();
        let dc = BeginPaint(hwnd, &mut paint);
        let mut client = Rect {
            left: 0,
            top: 0,
            right: 0,
            bottom: BAR_HEIGHT.load(Ordering::Relaxed),
        };
        GetClientRect(hwnd, &mut client);

        let background = CreateSolidBrush(COLOR_BG);
        FillRect(dc, &client, background);
        DeleteObject(background);

        let top_line = Rect {
            left: 0,
            top: 0,
            right: client.right,
            bottom: 2,
        };
        let line_brush = CreateSolidBrush(COLOR_LINE);
        FillRect(dc, &top_line, line_brush);
        DeleteObject(line_brush);

        let height = client.bottom;
        let hovered = HOVERED_ITEM.load(Ordering::Relaxed);

        let start = start_rect(height);
        draw_round_rect(
            dc,
            &start,
            if hovered == START_ID {
                COLOR_CARD_HOVER
            } else {
                COLOR_CARD
            },
            12,
        );
        draw_text(
            dc,
            "W",
            Rect {
                left: start.left + 8,
                top: start.top,
                right: start.left + 38,
                bottom: start.bottom,
            },
            16,
            FW_SEMIBOLD,
            COLOR_ACCENT,
            DT_CENTER,
        );
        draw_text(
            dc,
            "Start",
            Rect {
                left: start.left + 42,
                top: start.top,
                right: start.right - 8,
                bottom: start.bottom,
            },
            13,
            FW_SEMIBOLD,
            COLOR_TEXT,
            DT_LEFT,
        );

        let divider = Rect {
            left: 148,
            top: (height - 28) / 2,
            right: 149,
            bottom: (height + 28) / 2,
        };
        let divider_brush = CreateSolidBrush(COLOR_LINE);
        FillRect(dc, &divider, divider_brush);
        DeleteObject(divider_brush);

        let actions = [("EX", "Explorer"), ("ST", "Settings"), ("TM", "Task Manager")];
        for (index, (badge, label)) in actions.iter().enumerate() {
            let rect = action_rect(index as i32, client.right, height);
            let item_id = index as i32 + 1;
            draw_round_rect(
                dc,
                &rect,
                if hovered == item_id {
                    COLOR_CARD_HOVER
                } else {
                    COLOR_CARD
                },
                12,
            );
            draw_circle(
                dc,
                &Rect {
                    left: rect.left + 7,
                    top: rect.top + 6,
                    right: rect.left + 31,
                    bottom: rect.bottom - 6,
                },
                COLOR_BG,
            );
            draw_text(
                dc,
                badge,
                Rect {
                    left: rect.left + 7,
                    top: rect.top + 6,
                    right: rect.left + 31,
                    bottom: rect.bottom - 6,
                },
                10,
                FW_SEMIBOLD,
                COLOR_ACCENT,
                DT_CENTER,
            );
            draw_text(
                dc,
                label,
                Rect {
                    left: rect.left + 38,
                    top: rect.top,
                    right: rect.right - 6,
                    bottom: rect.bottom,
                },
                12,
                FW_SEMIBOLD,
                COLOR_TEXT,
                DT_LEFT,
            );
        }

        let width = client.right;
        if width >= 950 {
            draw_text(
                dc,
                "CTRL + ALT + Q  TO EXIT",
                Rect {
                    left: width - 380,
                    top: 0,
                    right: width - 238,
                    bottom: height,
                },
                10,
                FW_SEMIBOLD,
                COLOR_MUTED,
                DT_CENTER,
            );
        }

        let mut time: SystemTime = zeroed();
        GetLocalTime(&mut time);
        let time_label = format!("{:02}:{:02}", time.hour, time.minute);
        let date_label = format!("{:04}-{:02}-{:02}", time.year, time.month, time.day);
        draw_text(
            dc,
            &time_label,
            Rect {
                left: width - 230,
                top: 4,
                right: width - 116,
                bottom: height / 2 + 2,
            },
            15,
            FW_SEMIBOLD,
            COLOR_TEXT,
            DT_CENTER,
        );
        draw_text(
            dc,
            &date_label,
            Rect {
                left: width - 230,
                top: height / 2,
                right: width - 116,
                bottom: height - 3,
            },
            9,
            FW_NORMAL,
            COLOR_MUTED,
            DT_CENTER,
        );

        let exit = exit_rect(width, height);
        draw_round_rect(
            dc,
            &exit,
            if hovered == EXIT_ID {
                rgb(104, 51, 61)
            } else {
                COLOR_CARD
            },
            12,
        );
        draw_text(
            dc,
            "EXIT",
            exit,
            12,
            FW_SEMIBOLD,
            if hovered == EXIT_ID {
                rgb(255, 190, 195)
            } else {
                COLOR_TEXT
            },
            DT_CENTER,
        );

        EndPaint(hwnd, &paint);
    }

    unsafe extern "system" fn window_proc(
        hwnd: Hwnd,
        message: u32,
        w_param: usize,
        l_param: isize,
    ) -> Lresult {
        match message {
            WM_CREATE => {
                if SetTimer(hwnd, TIMER_ID, 1000, null_mut()) == 0 {
                    show_error("The taskbar clock could not be started.");
                }
                if RegisterHotKey(hwnd, HOTKEY_ID, MOD_CONTROL | MOD_ALT, b'Q' as u32) == 0 {
                    show_error("The exit hotkey is unavailable. Use the EXIT button instead.");
                }
                0
            }
            WM_PAINT => {
                draw_bar(hwnd);
                0
            }
            WM_ERASEBKGND => 1,
            WM_TIMER => {
                if w_param == TIMER_ID {
                    InvalidateRect(hwnd, null(), 0);
                }
                0
            }
            WM_HOTKEY => {
                if w_param == HOTKEY_ID as usize {
                    DestroyWindow(hwnd);
                }
                0
            }
            WM_MOUSEMOVE => {
                let x = signed_low(l_param);
                let y = signed_high(l_param);
                let mut client = Rect {
                    left: 0,
                    top: 0,
                    right: 0,
                    bottom: BAR_HEIGHT.load(Ordering::Relaxed),
                };
                GetClientRect(hwnd, &mut client);

                let mut hovered = 0;
                let height = client.bottom;
                let start = start_rect(height);
                if contains(&start, x, y) {
                    hovered = START_ID;
                } else if contains(&exit_rect(client.right, height), x, y) {
                    hovered = EXIT_ID;
                } else {
                    for index in 0..3 {
                        if contains(&action_rect(index, client.right, height), x, y) {
                            hovered = index + 1;
                            break;
                        }
                    }
                }
                if HOVERED_ITEM.swap(hovered, Ordering::Relaxed) != hovered {
                    InvalidateRect(hwnd, null(), 0);
                }

                let mut tracking = TrackMouseEventData {
                    size: std::mem::size_of::<TrackMouseEventData>() as u32,
                    flags: TME_LEAVE,
                    hwnd,
                    hover_time: 0,
                };
                TrackMouseEvent(&mut tracking);
                0
            }
            WM_MOUSELEAVE => {
                HOVERED_ITEM.store(0, Ordering::Relaxed);
                InvalidateRect(hwnd, null(), 0);
                0
            }
            WM_LBUTTONUP => {
                let x = signed_low(l_param);
                let y = signed_high(l_param);
                let mut client = Rect {
                    left: 0,
                    top: 0,
                    right: 0,
                    bottom: BAR_HEIGHT.load(Ordering::Relaxed),
                };
                GetClientRect(hwnd, &mut client);
                let height = client.bottom;

                if contains(&start_rect(height), x, y) {
                    keybd_event(VK_LWIN, 0, 0, 0);
                    keybd_event(VK_LWIN, 0, KEYEVENTF_KEYUP, 0);
                } else if contains(&exit_rect(client.right, height), x, y) {
                    DestroyWindow(hwnd);
                } else {
                    for index in 0..3 {
                        if contains(&action_rect(index, client.right, height), x, y) {
                            match index {
                                0 => launch("explorer.exe"),
                                1 => launch("ms-settings:"),
                                2 => launch("taskmgr.exe"),
                                _ => {}
                            }
                            break;
                        }
                    }
                }
                0
            }
            WM_CLOSE => {
                DestroyWindow(hwnd);
                0
            }
            WM_DESTROY => {
                KillTimer(hwnd, TIMER_ID);
                UnregisterHotKey(hwnd, HOTKEY_ID);
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(hwnd, message, w_param, l_param),
        }
    }

    pub fn run() {
        let class_name = wide(CLASS_NAME);
        let title = wide(WINDOW_TITLE);
        let instance = unsafe { GetModuleHandleW(null()) };

        let screen_width = unsafe { GetSystemMetrics(SM_CXSCREEN) };
        let screen_height = unsafe { GetSystemMetrics(SM_CYSCREEN) };
        let shell_class = wide("Shell_TrayWnd");
        let taskbar = unsafe { FindWindowW(shell_class.as_ptr(), null()) };
        let mut taskbar_rect = Rect {
            left: 0,
            top: screen_height - FALLBACK_HEIGHT,
            right: screen_width,
            bottom: screen_height,
        };
        if !taskbar.is_null() {
            let mut found_rect: Rect = unsafe { zeroed() };
            if unsafe { GetWindowRect(taskbar, &mut found_rect) } != 0
                && found_rect.bottom > found_rect.top
                && found_rect.bottom >= screen_height - 4
            {
                taskbar_rect = found_rect;
            }
        }

        let height = (taskbar_rect.bottom - taskbar_rect.top).clamp(48, 80);
        BAR_HEIGHT.store(height, Ordering::Relaxed);
        let y = screen_height - height;

        let class = WndClassW {
            style: 0,
            wnd_proc: Some(window_proc),
            class_extra: 0,
            window_extra: 0,
            instance,
            icon: null_mut(),
            cursor: null_mut(),
            background: null_mut(),
            menu_name: null(),
            class_name: class_name.as_ptr(),
        };
        if unsafe { RegisterClassW(&class) } == 0 {
            show_error("Could not register the taskbar window.");
            return;
        }

        let hwnd = unsafe {
            CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
                class_name.as_ptr(),
                title.as_ptr(),
                WS_POPUP,
                0,
                y,
                screen_width,
                height,
                null_mut(),
                null_mut(),
                instance,
                null_mut(),
            )
        };
        if hwnd.is_null() {
            show_error("Could not create the taskbar window.");
            return;
        }
        unsafe {
            ShowWindow(hwnd, SW_SHOWNORMAL);
            UpdateWindow(hwnd);
        }

        let mut message: Message = unsafe { zeroed() };
        loop {
            let result = unsafe { GetMessageW(&mut message, null_mut(), 0, 0) };
            if result <= 0 {
                if result == -1 {
                    show_error("The Windows message loop failed.");
                }
                break;
            }
            unsafe {
                TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
    }
}

#[cfg(windows)]
fn main() {
    app::run();
}
