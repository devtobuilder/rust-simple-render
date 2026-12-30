use std::ptr;
#[cfg(target_os = "windows")] // When this is used, the compiler will only interpret the below statement when the build's target OS is windows.
use windows_sys::Win32::{ // Imports the functions and values we need from Windows Sys (Just the graphics and window-related stuff for now)
    Foundation::{HWND, LPARAM, LRESULT, WPARAM},
    System::LibraryLoader::GetModuleHandleW,
    UI::WindowsAndMessaging::{
        DefWindowProcW, PostQuitMessage, RegisterClassW, 
        WM_PAINT, WM_DESTROY, WNDCLASSW, CreateWindowExW, 
        DispatchMessageW, GetMessageW, TranslateMessage, 
        CW_USEDEFAULT, MSG, WS_OVERLAPPEDWINDOW, WS_VISIBLE,
    },
    Graphics::Gdi::{
        CreateSolidBrush, BeginPaint, EndPaint, 
        SetPixel, PAINTSTRUCT
    }
};

unsafe extern "system" fn wndproc( // This is the callback from Windows regarding window-related action & data callbacks
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM, // (W)PARAM (W)RESULT -> W measn "Word", Typically used for small numbers
    lparam: LPARAM // (L)PARAM (L)RESULT -> L means "Long", Typically used for addresses and extra-sepecific data.
) -> LRESULT {
    match msg {
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            unsafe {
                let hdc = BeginPaint(hwnd, &mut ps);
                SetPixel(hdc, 100, 100, 0x00FFFFFF);
                EndPaint(hwnd, &ps);
            }
            0
        }
        WM_DESTROY => {
            unsafe {PostQuitMessage(0)};
            0
        }
        _ => unsafe {DefWindowProcW(hwnd, msg, wparam, lparam)}
    }
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(target_os = "windows")]
fn init_windows(window_name: &str) {
    let hinstance = unsafe { GetModuleHandleW(ptr::null()) };
    let class_name: Vec<u16> = to_wide(window_name);
    let bg_brush = unsafe { CreateSolidBrush(0x00402010) };
    let wc = WNDCLASSW {
        lpfnWndProc: Some(wndproc),
        hInstance: hinstance,
        lpszClassName: class_name.as_ptr(),
        hbrBackground: bg_brush,
        ..Default::default()
    };
    let atom = unsafe { RegisterClassW(&wc) };
    assert!(atom != 0, "Failed to register window class.");
    // 6. Prepare the visible window title (UTF-16, null-terminated)
    let title: Vec<u16> = to_wide("My First Rust Window");

    // 7. Create and show the window
    let hwnd = unsafe { CreateWindowExW(
        0,                                  // Optional extended styles
        class_name.as_ptr(),                // Must match the registered class name!
        title.as_ptr(),                     // Text shown in the title bar
        WS_OVERLAPPEDWINDOW | WS_VISIBLE,   // Standard window border + show immediately
        CW_USEDEFAULT, CW_USEDEFAULT,       // Default X, Y screen position
        800, 600,                           // Width and height in pixels
        ptr::null_mut(),                    // No parent window
        ptr::null_mut(),                    // No menu bar
        hinstance,                          // Your app's executable handle
        ptr::null(),                        // No extra creation data
    ) };
    assert!(!hwnd.is_null(), "Failed to create window");

    // 8. Keep the window alive by pumping OS messages until `PostQuitMessage` is called
    unsafe {
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    println!("Window class registered! Atom: {atom}");
}

pub fn init_display(window_name: &str) {
    #[cfg(target_os = "windows")]
    init_windows(window_name);
    #[cfg(not(target_os = "windows"))]
    println!("The operating system you are using is unsupported.")
}