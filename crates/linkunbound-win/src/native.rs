//! The one place in the workspace where `unsafe` is allowed. Every call here is
//! a Win32 entry point with no safe wrapper; the `Unsafe stays where it was
//! audited` step of `rules.yml` names this file and fails on any other.
#![allow(unsafe_code)]

use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{
    CloseHandle, ERROR_ACCESS_DENIED, ERROR_PIPE_BUSY, GENERIC_WRITE, GlobalFree, HANDLE, HLOCAL,
    HWND, LPARAM, LRESULT, LocalFree, POINT, RECT, WPARAM,
};
use windows::Win32::Graphics::Dwm::{
    DWM_BB_BLURREGION, DWM_BB_ENABLE, DWM_BLURBEHIND, DWM_SYSTEMBACKDROP_TYPE,
    DWM_WINDOW_CORNER_PREFERENCE, DWMSBT_NONE, DWMSBT_TRANSIENTWINDOW, DWMWA_SYSTEMBACKDROP_TYPE,
    DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
    DwmEnableBlurBehindWindow, DwmExtendFrameIntoClientArea, DwmSetWindowAttribute,
};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, CreateRectRgn, DIB_RGB_COLORS, DeleteObject,
    GetDC, GetDIBits, GetMonitorInfoW, GetObjectW, HBITMAP, HMONITOR, MONITOR_DEFAULTTONEAREST,
    MONITORINFO, MonitorFromPoint, MonitorFromWindow, ReleaseDC,
};
use windows::Win32::Security::Authorization::{
    ConvertSidToStringSidW, GetSecurityInfo, SE_KERNEL_OBJECT,
};
use windows::Win32::Security::{
    GetSidSubAuthority, GetSidSubAuthorityCount, GetTokenInformation, OWNER_SECURITY_INFORMATION,
    PSECURITY_DESCRIPTOR, PSID, TOKEN_INFORMATION_CLASS, TOKEN_MANDATORY_LABEL, TOKEN_QUERY,
    TOKEN_USER, TokenElevationType, TokenElevationTypeFull, TokenIntegrityLevel, TokenUser,
};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_SHARE_NONE, FlushFileBuffers, OPEN_EXISTING, READ_CONTROL,
    SECURITY_IDENTIFICATION, SECURITY_SQOS_PRESENT, WriteFile,
};
use windows::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
};
use windows::Win32::System::Environment::GetCommandLineW;
use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock};
use windows::Win32::System::Ole::CF_UNICODETEXT;
use windows::Win32::System::Pipes::{GetNamedPipeServerProcessId, PeekNamedPipe, WaitNamedPipeW};
use windows::Win32::System::RemoteDesktop::ProcessIdToSessionId;
use windows::Win32::System::Threading::{
    AttachThreadInput, CreateProcessW, DeleteProcThreadAttributeList, EXTENDED_STARTUPINFO_PRESENT,
    GetCurrentProcess, GetCurrentProcessId, GetCurrentThreadId, InitializeProcThreadAttributeList,
    LPPROC_THREAD_ATTRIBUTE_LIST, OpenProcess, OpenProcessToken,
    PROC_THREAD_ATTRIBUTE_PARENT_PROCESS, PROCESS_CREATE_PROCESS, PROCESS_INFORMATION,
    PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
    STARTUPINFOEXW, UpdateProcThreadAttribute,
};
use windows::Win32::UI::Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW};
use windows::Win32::UI::Controls::MARGINS;
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, GetDpiForWindow, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, SetFocus, VK_SHIFT, VkKeyScanW};
use windows::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
use windows::Win32::UI::Shell::{SHCNE_ASSOCCHANGED, SHCNF_IDLIST, SHChangeNotify};
use windows::Win32::UI::Shell::{SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON, SHGetFileInfoW};
use windows::Win32::UI::WindowsAndMessaging::{
    ASFW_ANY, AllowSetForegroundWindow, GWL_EXSTYLE, GWL_STYLE, GetCursorPos, GetForegroundWindow,
    GetShellWindow, GetWindowLongPtrW, GetWindowThreadProcessId, HWND_TOPMOST, ICON_BIG,
    ICON_SMALL, IsHungAppWindow, SPI_GETHIGHCONTRAST, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE,
    SWP_NOSIZE, SWP_NOZORDER, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SendMessageW,
    SetForegroundWindow, SetWindowLongPtrW, SetWindowPos, SystemParametersInfoW, WM_SETICON,
    WS_EX_DLGMODALFRAME, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_SYSMENU,
};
use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, HICON, ICONINFO};
use windows::Win32::UI::WindowsAndMessaging::{
    GetWindowRect, KillTimer, SPI_SETWORKAREA, SetTimer, WM_DISPLAYCHANGE, WM_NCDESTROY,
    WM_SETTINGCHANGE, WM_TIMER,
};

use windows::core::Owned;

use crate::app_key::app_key;

/// A windowed program has no console of its own; this borrows the one it was started from, when
/// there is one, so `cargo tauri dev` still reads what it prints and a double click in Explorer
/// opens nothing. Fails, harmlessly, when nothing started it from a console.
pub fn attach_parent_console() -> bool {
    unsafe { AttachConsole(ATTACH_PARENT_PROCESS) }.is_ok()
}

/// Tells the shell the association keys changed. Without it Explorer keeps
/// serving the previous default until something else invalidates its cache.
pub fn notify_associations_changed() {
    unsafe {
        SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None);
    }
}

#[must_use]
pub fn cursor() -> Option<(i32, i32)> {
    let mut point = POINT::default();
    unsafe { GetCursorPos(&mut point) }.ok()?;
    Some((point.x, point.y))
}

/// The work area, not the screen: otherwise the picker lands under the taskbar.
#[must_use]
pub fn work_area_at(x: i32, y: i32) -> Option<(i32, i32, i32, i32)> {
    let monitor: HMONITOR = unsafe { MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST) };
    let mut info = MONITORINFO {
        cbSize: u32::try_from(std::mem::size_of::<MONITORINFO>()).ok()?,
        ..Default::default()
    };
    if !unsafe { GetMonitorInfoW(monitor, &mut info) }.as_bool() {
        return None;
    }
    let area = info.rcWork;
    Some((
        area.left,
        area.top,
        area.right - area.left,
        area.bottom - area.top,
    ))
}

const SCALE_WATCH: usize = 0x7AB5;
/// Long enough for the work area to follow the new scale, which Windows announces after it.
const SETTLE_MS: u32 = 250;

/// Windows can leave a window that nothing moves at the old scale for good, hidden or not: no
/// `WM_DPICHANGED` comes until it moves. Watches the window for a change of display and moves it.
pub fn follow_the_scale(window: isize) {
    let hwnd = HWND(window as *mut std::ffi::c_void);
    let _ = unsafe { SetWindowSubclass(hwnd, Some(watch_the_scale), SCALE_WATCH, 0) };
}

unsafe extern "system" fn watch_the_scale(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    _data: usize,
) -> LRESULT {
    match message {
        WM_TIMER if wparam.0 == SCALE_WATCH => {
            let _ = unsafe { KillTimer(Some(hwnd), SCALE_WATCH) };
            if scale_is_stale(hwnd) {
                nudge(hwnd);
            }
            return LRESULT(0);
        }
        WM_NCDESTROY => {
            let _ = unsafe { RemoveWindowSubclass(hwnd, Some(watch_the_scale), SCALE_WATCH) };
        }
        _ if display_changed(message, wparam.0) => unsafe {
            SetTimer(Some(hwnd), SCALE_WATCH, SETTLE_MS, None);
        },
        _ => {}
    }
    unsafe { DefSubclassProc(hwnd, message, wparam, lparam) }
}

/// A new scale is announced as a new display mode, then as a new work area.
fn display_changed(message: u32, wparam: usize) -> bool {
    message == WM_DISPLAYCHANGE
        || (message == WM_SETTINGCHANGE && wparam == SPI_SETWORKAREA.0 as usize)
}

fn scale_is_stale(hwnd: HWND) -> bool {
    let monitor = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) };
    let (mut dpi, mut unused) = (0, 0);
    // A window that is gone reports none, and the nearest screen would still report its own.
    let ours = unsafe { GetDpiForWindow(hwnd) };
    ours != 0
        && unsafe { GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut unused) }.is_ok()
        && dpi != ours
}

/// A pixel over and back: asking for the place it already has moves nothing.
fn nudge(hwnd: HWND) {
    let mut rect = RECT::default();
    if unsafe { GetWindowRect(hwnd, &mut rect) }.is_err() {
        return;
    }
    for x in [rect.left + 1, rect.left] {
        let _ = unsafe {
            SetWindowPos(
                hwnd,
                None,
                x,
                rect.top,
                0,
                0,
                SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
            )
        };
    }
}

/// A tool window is kept out of the taskbar and the alt-tab list. The picker is
/// summoned by a click and dismissed by one: an entry standing there outlives
/// the window it names, with no icon of its own to show. Raised without being
/// activated: the front is asked for separately, once, by `take_the_keyboard`.
pub fn keep_off_the_taskbar(window: isize) {
    let hwnd = HWND(window as *mut std::ffi::c_void);
    let style = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) };
    unsafe {
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style | WS_EX_TOOLWINDOW.0 as isize);
    }
    let _ = unsafe {
        SetWindowPos(
            hwnd,
            Some(HWND_TOPMOST),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        )
    };
}

/// The picker wears the material of Windows 11's menus and flyouts, drawn by DWM behind a sheet
/// left clear. DWM also rounds the corners and casts the shadow a frameless window lacks.
pub fn wear_acrylic(window: isize, dark: bool) -> bool {
    let whole = MARGINS {
        cxLeftWidth: -1,
        cxRightWidth: -1,
        cyTopHeight: -1,
        cyBottomHeight: -1,
    };
    framed_by_dwm(window, dark, &whole, DWMSBT_TRANSIENTWINDOW)
}

/// DWM drops Acrylic on its own only when transparency goes, not when contrast asks for a sheet.
pub fn take_off_acrylic(window: isize) -> bool {
    let hwnd = HWND(window as *mut std::ffi::c_void);
    let none = MARGINS::default();
    let backdrop = DWMSBT_NONE;
    unsafe {
        DwmExtendFrameIntoClientArea(hwnd, &none).is_ok()
            && DwmSetWindowAttribute(
                hwnd,
                DWMWA_SYSTEMBACKDROP_TYPE,
                (&raw const backdrop).cast(),
                size_of::<DWM_SYSTEMBACKDROP_TYPE>() as u32,
            )
            .is_ok()
    }
}

/// DWM shadows only a window with some frame in its client area.
pub fn wear_solid(window: isize, dark: bool) -> bool {
    let edge = MARGINS {
        cxLeftWidth: 1,
        cxRightWidth: 1,
        cyTopHeight: 1,
        cyBottomHeight: 1,
    };
    framed_by_dwm(window, dark, &edge, DWMSBT_NONE)
}

fn framed_by_dwm(
    window: isize,
    dark: bool,
    margins: &MARGINS,
    backdrop: DWM_SYSTEMBACKDROP_TYPE,
) -> bool {
    let hwnd = HWND(window as *mut std::ffi::c_void);
    let dark = windows::core::BOOL::from(dark);
    let corner = DWMWCP_ROUND;
    // winit keeps the system menu on a frameless window, and over an extended frame DWM draws
    // its close button.
    let style = unsafe { GetWindowLongPtrW(hwnd, GWL_STYLE) };
    unsafe {
        SetWindowLongPtrW(hwnd, GWL_STYLE, style & !(WS_SYSMENU.0 as isize));
        let _ = SetWindowPos(
            hwnd,
            None,
            0,
            0,
            0,
            0,
            SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            (&raw const dark).cast(),
            size_of::<windows::core::BOOL>() as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            (&raw const corner).cast(),
            size_of::<DWM_WINDOW_CORNER_PREFERENCE>() as u32,
        );
        DwmExtendFrameIntoClientArea(hwnd, margins).is_ok()
            && DwmSetWindowAttribute(
                hwnd,
                DWMWA_SYSTEMBACKDROP_TYPE,
                (&raw const backdrop).cast(),
                size_of::<DWM_SYSTEMBACKDROP_TYPE>() as u32,
            )
            .is_ok()
    }
}

/// High contrast draws no material and no see-through pixels.
#[must_use]
pub fn blends_windows() -> bool {
    let mut contrast = HIGHCONTRASTW {
        cbSize: size_of::<HIGHCONTRASTW>() as u32,
        ..Default::default()
    };
    let high = unsafe {
        SystemParametersInfoW(
            SPI_GETHIGHCONTRAST,
            contrast.cbSize,
            Some((&raw mut contrast).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    }
    .is_ok()
        && contrast.dwFlags.contains(HCF_HIGHCONTRASTON);
    !high
}

/// winit asks for see-through pixels only when the window is made, and a restarted DWM forgets.
pub fn keep_see_through(window: isize) {
    let region = unsafe { CreateRectRgn(0, 0, -1, -1) };
    let blur = DWM_BLURBEHIND {
        dwFlags: DWM_BB_ENABLE | DWM_BB_BLURREGION,
        fEnable: true.into(),
        hRgnBlur: region,
        fTransitionOnMaximized: false.into(),
    };
    unsafe {
        let _ = DwmEnableBlurBehindWindow(HWND(window as *mut std::ffi::c_void), &blur);
        let _ = DeleteObject(region.into());
    }
}

/// Slides `window` just below `above` in the topmost band, so what `above` draws covers it.
pub fn tuck_under(window: isize, above: isize) {
    let _ = unsafe {
        SetWindowPos(
            HWND(window as *mut std::ffi::c_void),
            Some(HWND(above as *mut std::ffi::c_void)),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        )
    };
}

/// Windows draws the window's own icon beside the title, and this one has nothing to say there
/// that the title does not. Clearing both icons alone still leaves the frame reserving the space,
/// so the window is given a dialog's frame, which draws none.
pub fn strip_title_icon(window: isize) {
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::WindowsAndMessaging::{IDI_APPLICATION, LoadIconW};

    let hwnd = HWND(window as *mut std::ffi::c_void);
    let style = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) };
    unsafe {
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style | WS_EX_DLGMODALFRAME.0 as isize);
    }
    let _ = unsafe {
        SetWindowPos(
            hwnd,
            None,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_FRAMECHANGED,
        )
    };
    // One that never had an icon draws the generic: it is given ours, shared and so never freed.
    let ours = unsafe {
        GetModuleHandleW(None).and_then(|exe| LoadIconW(Some(exe.into()), IDI_APPLICATION))
    };
    for icon in [ours.map_or(0, |icon| icon.0 as isize), 0] {
        for size in [ICON_SMALL, ICON_BIG] {
            let size = Some(WPARAM(size as usize));
            unsafe { SendMessageW(hwnd, WM_SETICON, size, Some(LPARAM(icon))) };
        }
    }
}

/// The digit a key would type unshifted. Slint hands over the character the
/// layout produced, so `Shift+1` arrives as `!` on a Spanish keyboard, `@` on a
/// US one, and so on: without asking Windows which key that was, holding Shift
/// silently broke the very shortcut it is meant to modify.
#[must_use]
pub fn digit_behind(typed: char) -> Option<u32> {
    let scan = unsafe { VkKeyScanW(typed as u16) };
    if scan == -1 {
        return None;
    }
    let virtual_key = u32::from(u16::try_from(scan).ok()? & 0x00ff);
    // VK_1 through VK_9 share their codes with the ASCII digits.
    (0x31..=0x39)
        .contains(&virtual_key)
        .then(|| virtual_key - 0x30)
}

#[must_use]
pub fn is_in_front(window: isize) -> bool {
    unsafe { GetForegroundWindow() }.0 as isize == window
}

/// Whether the window in front is one of this process's own — the notice, say — or the settings
/// window the picker itself opened, rather than somebody else's taking the picker's place.
#[must_use]
pub fn front_is_ours() -> bool {
    let front = unsafe { GetForegroundWindow() };
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(front, Some(&raw mut pid)) };
    if pid == std::process::id() {
        return true;
    }
    foreground_process_path().is_some_and(|path| {
        Path::new(&path)
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| {
                name.eq_ignore_ascii_case(&format!("{}.exe", linkunbound_core::SETTINGS))
            })
    })
}

/// The window in front, whoever's it is: what the picker was shown over, so that its going
/// somewhere else can be told from its staying put.
#[must_use]
pub fn front_window() -> isize {
    unsafe { GetForegroundWindow() }.0 as isize
}

/// One answer of a process's token, in u64 words: what comes back may hold a pointer, and has to
/// be read at its alignment.
fn token_says(process: HANDLE, what: TOKEN_INFORMATION_CLASS) -> Option<Vec<u64>> {
    let mut token = HANDLE::default();
    unsafe { OpenProcessToken(process, TOKEN_QUERY, &raw mut token) }.ok()?;
    // SAFETY: the token was just opened here and nobody else closes it.
    let token = unsafe { Owned::new(token) };
    let mut needed = 0u32;
    let _ = unsafe { GetTokenInformation(*token, what, None, 0, &raw mut needed) };
    let mut said = vec![0u64; (needed as usize).div_ceil(8)];
    let room = Some(said.as_mut_ptr().cast());
    unsafe { GetTokenInformation(*token, what, room, needed, &raw mut needed) }.ok()?;
    (!said.is_empty()).then_some(said)
}

fn account_of(process: HANDLE) -> Option<String> {
    let said = token_says(process, TokenUser)?;
    // SAFETY: Windows filled the buffer with a TOKEN_USER of the size it asked for.
    let user = unsafe { &*said.as_ptr().cast::<TOKEN_USER>() };
    spelled(user.User.Sid)
}

/// The account this process runs as, spelled the way a security descriptor string reads it.
#[must_use]
pub fn current_user_sid() -> Option<String> {
    account_of(unsafe { GetCurrentProcess() })
}

/// Where most programs run. A sandboxed browser is below it, and an elevated one above.
const MEDIUM: u32 = 0x2000;

/// How much Windows lets a process reach, as a number that grows with it.
fn integrity_of(process: HANDLE) -> Option<u32> {
    let said = token_says(process, TokenIntegrityLevel)?;
    // SAFETY: Windows filled the buffer with a TOKEN_MANDATORY_LABEL, whose SID ends in the level.
    unsafe {
        let sid = (*said.as_ptr().cast::<TOKEN_MANDATORY_LABEL>()).Label.Sid;
        let last = (*GetSidSubAuthorityCount(sid)).checked_sub(1)?;
        Some(*GetSidSubAuthority(sid, u32::from(last)))
    }
}

/// A link goes up or across, never down, and what cannot be read is not told. A sandboxed copy
/// still reaches the resident, which is above it.
fn may_be_told(listener: Option<u32>, own: Option<u32>) -> bool {
    matches!((listener, own), (Some(listener), Some(own)) if listener >= own.min(MEDIUM))
}

/// Opened with the little a sandboxed copy may ask of a process above it.
fn known(pid: u32) -> Option<Owned<HANDLE>> {
    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }.ok()?;
    // SAFETY: just opened here, and closed by nobody else.
    Some(unsafe { Owned::new(process) })
}

/// The process listening at the other end, when it is one a link may be handed to.
fn listener_at(pipe: HANDLE) -> Option<u32> {
    let mut pid = 0u32;
    unsafe { GetNamedPipeServerProcessId(pipe, &raw mut pid) }.ok()?;
    let listener = integrity_of(*known(pid)?);
    let own = integrity_of(unsafe { GetCurrentProcess() });
    (owned_by_this_user(pipe) && may_be_told(listener, own)).then_some(pid)
}

/// Started by an elevated program, this copy would open every browser elevated too. It starts
/// itself again as a child of the desktop, with the same arguments, and says whether it did.
/// Only for the split token of one account: with no plain half to go back to there is no point.
#[must_use]
pub fn started_over_on_the_desktop() -> bool {
    let own = unsafe { GetCurrentProcess() };
    let split = token_says(own, TokenElevationType)
        .is_some_and(|said| said[0] as u32 == TokenElevationTypeFull.0 as u32);
    split && child_of_the_desktop().is_ok()
}

/// A copy a sandboxed program started runs below the rest, and would not be told their links.
#[must_use]
pub fn runs_where_most_do() -> bool {
    integrity_of(unsafe { GetCurrentProcess() }).is_some_and(|own| own >= MEDIUM)
}

fn child_of_the_desktop() -> windows::core::Result<()> {
    let refused = || windows::core::Error::from(ERROR_ACCESS_DENIED);
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(GetShellWindow(), Some(&raw mut pid)) };
    let wanted = PROCESS_CREATE_PROCESS | PROCESS_QUERY_LIMITED_INFORMATION;
    // SAFETY: opened here and closed by nobody else.
    let desktop = unsafe { Owned::new(OpenProcess(wanted, false, pid)?) };
    let plain = integrity_of(*desktop).is_some_and(|level| level <= MEDIUM);
    if !plain || account_of(*desktop) != current_user_sid() {
        return Err(refused());
    }
    let program = std::env::current_exe().map_err(|_| refused())?;
    let program = windows::core::HSTRING::from(program.as_os_str());
    let mut room = 0usize;
    let _ = unsafe { InitializeProcThreadAttributeList(None, 1, None, &raw mut room) };
    let mut held = vec![0u64; room.div_ceil(8)];
    let list = LPPROC_THREAD_ATTRIBUTE_LIST(held.as_mut_ptr().cast());
    let mut born = PROCESS_INFORMATION::default();
    // SAFETY: the list, the handle it points at and the copied line all outlive the call, and
    // the two handles it returns are closed here.
    unsafe {
        let mut line = GetCommandLineW().as_wide().to_vec();
        line.push(0);
        InitializeProcThreadAttributeList(Some(list), 1, None, &raw mut room)?;
        let parent: *const HANDLE = &raw const *desktop;
        let done = UpdateProcThreadAttribute(
            list,
            0,
            PROC_THREAD_ATTRIBUTE_PARENT_PROCESS as usize,
            Some(parent.cast()),
            size_of::<HANDLE>(),
            None,
            None,
        )
        .and_then(|()| {
            let mut how = STARTUPINFOEXW::default();
            how.StartupInfo.cb = size_of::<STARTUPINFOEXW>() as u32;
            how.lpAttributeList = list;
            CreateProcessW(
                &program,
                Some(windows::core::PWSTR(line.as_mut_ptr())),
                None,
                None,
                false,
                EXTENDED_STARTUPINFO_PRESENT,
                None,
                None,
                (&raw const how).cast(),
                &raw mut born,
            )
        });
        DeleteProcThreadAttributeList(list);
        done?;
        let _ = AllowSetForegroundWindow(born.dwProcessId);
        let _ = CloseHandle(born.hThread);
        let _ = CloseHandle(born.hProcess);
    }
    Ok(())
}

fn spelled(sid: PSID) -> Option<String> {
    let mut text = windows::core::PWSTR::null();
    unsafe { ConvertSidToStringSidW(sid, &raw mut text) }.ok()?;
    let sid = unsafe { text.to_string() }.ok();
    unsafe {
        let _ = LocalFree(Some(HLOCAL(text.0.cast())));
    }
    sid
}

/// No other non-admin account can name this user as owner, so a pipe somebody else took first
/// under our name is told apart before the link is written.
fn owned_by_this_user(pipe: HANDLE) -> bool {
    let mut owner = PSID::default();
    let mut descriptor = PSECURITY_DESCRIPTOR::default();
    let status = unsafe {
        GetSecurityInfo(
            pipe,
            SE_KERNEL_OBJECT,
            OWNER_SECURITY_INFORMATION,
            Some(&raw mut owner),
            None,
            None,
            None,
            Some(&raw mut descriptor),
        )
    };
    if status.is_err() {
        return false;
    }
    let theirs = spelled(owner);
    unsafe {
        let _ = LocalFree(Some(HLOCAL(descriptor.0)));
    }
    theirs.is_some() && theirs == current_user_sid()
}

/// The Remote Desktop session this process runs in: one account signed in twice keeps two.
#[must_use]
pub fn current_session() -> Option<u32> {
    let mut session = 0u32;
    unsafe { ProcessIdToSessionId(GetCurrentProcessId(), &raw mut session) }.ok()?;
    Some(session)
}

/// Only being closed to have its files replaced reopens it: a crash, a hang or a reboot does not.
pub fn reopened_with(line: &str) -> windows::core::Result<()> {
    use windows::Win32::System::Recovery::{
        RESTART_NO_CRASH, RESTART_NO_HANG, RESTART_NO_REBOOT, RegisterApplicationRestart,
    };

    unsafe {
        RegisterApplicationRestart(
            &windows::core::HSTRING::from(line),
            RESTART_NO_CRASH | RESTART_NO_HANG | RESTART_NO_REBOOT,
        )
    }
}

static AT_SESSION_END: std::sync::OnceLock<fn()> = std::sync::OnceLock::new();

/// A top-level window, never shown: a message-only one is not told that the session is ending.
pub fn on_session_end(then: fn()) -> bool {
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, RegisterClassW, WNDCLASSW, WS_EX_TOOLWINDOW, WS_POPUP,
    };

    if AT_SESSION_END.set(then).is_err() {
        return false;
    }
    let class = windows::core::w!("tabear.session-end");
    unsafe {
        let Ok(module) = GetModuleHandleW(None) else {
            return false;
        };
        let kind = WNDCLASSW {
            lpfnWndProc: Some(told_of_the_session),
            hInstance: module.into(),
            lpszClassName: class,
            ..Default::default()
        };
        if RegisterClassW(&raw const kind) == 0 {
            return false;
        }
        CreateWindowExW(
            WS_EX_TOOLWINDOW,
            class,
            windows::core::w!(""),
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(module.into()),
            None,
        )
        .is_ok()
    }
}

unsafe extern "system" fn told_of_the_session(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> windows::Win32::Foundation::LRESULT {
    use windows::Win32::UI::WindowsAndMessaging::{DefWindowProcW, WM_ENDSESSION};

    if message == WM_ENDSESSION && wparam.0 != 0 {
        if let Some(then) = AT_SESSION_END.get() {
            then();
        }
        return windows::Win32::Foundation::LRESULT(0);
    }
    unsafe { DefWindowProcW(window, message, wparam, lparam) }
}

#[cfg(test)]
fn reopens_with() -> (String, u32) {
    use windows::Win32::System::Recovery::GetApplicationRestartSettings;

    let mut line = [0u16; 1024];
    let mut size = line.len() as u32;
    let mut flags = 0;
    unsafe {
        GetApplicationRestartSettings(
            GetCurrentProcess(),
            Some(windows::core::PWSTR(line.as_mut_ptr())),
            &raw mut size,
            Some(&raw mut flags),
        )
    }
    .expect("this process is registered");
    let said = String::from_utf16_lossy(&line[..size as usize]);
    (said.trim_end_matches('\0').to_owned(), flags)
}

/// Whether a read from this pipe answers at once: with what is there, or with the other end gone.
#[must_use]
pub fn something_to_read(pipe: std::os::windows::io::BorrowedHandle<'_>) -> bool {
    use std::os::windows::io::AsRawHandle;

    let pipe = HANDLE(pipe.as_raw_handle());
    let mut waiting = 0u32;
    unsafe { PeekNamedPipe(pipe, None, 0, None, Some(&raw mut waiting), None) }.is_err()
        || waiting > 0
}

/// How often another listener is tried for, and for how long, when the one that answered is not
/// one to tell: listeners at one name take turns, and the resident's may be the next.
const TURNS: u32 = 16;
const TURNS_WITHIN: Duration = Duration::from_secs(2);

/// Opened for identification only: a server squatting the name before the resident took it would
/// otherwise be handed this process's token to impersonate.
fn open_to_write(path: &windows::core::HSTRING, until: Instant) -> Option<Owned<HANDLE>> {
    loop {
        let opened = unsafe {
            CreateFileW(
                path,
                GENERIC_WRITE.0 | READ_CONTROL.0,
                FILE_SHARE_NONE,
                None,
                OPEN_EXISTING,
                SECURITY_SQOS_PRESENT | SECURITY_IDENTIFICATION,
                None,
            )
        };
        match opened {
            // SAFETY: just opened here, and closed by nobody else.
            Ok(pipe) => return Some(unsafe { Owned::new(pipe) }),
            Err(busy) if busy.code() == ERROR_PIPE_BUSY.to_hresult() => {
                let left = until.saturating_duration_since(Instant::now()).as_millis() as u32;
                // Zero would ask for the pipe's own default wait instead of none.
                if left == 0 || !unsafe { WaitNamedPipeW(path, left) }.as_bool() {
                    return None;
                }
            }
            Err(_) => return None,
        }
    }
}

/// One line down a named pipe, to a listener this account can trust with it. True when the line
/// was written; false when nobody like that answers at the name.
///
/// The right to come forward belongs to the process the click started and dies with it, so the
/// server is handed it before the line, when this copy holds it at all: a launch from a process
/// that was not in front holds nothing to hand on, and the resident is left to its handshake.
#[must_use]
pub fn write_line_to_pipe(path: &str, line: &str) -> bool {
    let path = windows::core::HSTRING::from(path);
    let until = Instant::now() + TURNS_WITHIN;
    for _ in 0..TURNS {
        let Some(pipe) = open_to_write(&path, until) else {
            return false;
        };
        let Some(resident) = listener_at(*pipe) else {
            continue;
        };
        let _ = unsafe { AllowSetForegroundWindow(resident) };
        let body = format!("{line}\n");
        let mut written = 0u32;
        let wrote =
            unsafe { WriteFile(*pipe, Some(body.as_bytes()), Some(&raw mut written), None) };
        // Closing right after the write is a race the resident loses: a client gone before the
        // server accepted reads as a dead connection, and the line goes with it. The flush waits
        // until the other end has read.
        let _ = unsafe { FlushFileBuffers(*pipe) };
        return wrote.is_ok() && written as usize == body.len();
    }
    false
}

/// A window that is shown but never takes the activation: what is being typed keeps going where
/// it went.
pub fn never_activates(window: isize) {
    let hwnd = HWND(window as *mut std::ffi::c_void);
    let style = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) };
    unsafe {
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style | WS_EX_NOACTIVATE.0 as isize);
    }
}

/// Windows refuses `SetForegroundWindow` to a process that is not already in front, unless one
/// that is handed it the right — the copy the click started does, along with the link. When the
/// plain call is still refused, attaching to the input queue of the window in front lifts the
/// refusal; that is the handshake every launcher performs, and it fails against an elevated one.
pub fn take_the_keyboard(window: isize) {
    let hwnd = HWND(window as *mut std::ffi::c_void);
    let _ = unsafe { SetForegroundWindow(hwnd) };
    let _ = unsafe { SetFocus(Some(hwnd)) };
    if is_in_front(window) {
        return;
    }
    let front = unsafe { GetForegroundWindow() };
    let ours = unsafe { GetCurrentThreadId() };
    let theirs = unsafe { GetWindowThreadProcessId(front, None) };
    // Joined queues turn the other window's deactivation into a message waited on: against one
    // that no longer pumps, the resident would hang with it.
    if theirs == 0 || theirs == ours || unsafe { IsHungAppWindow(front) }.as_bool() {
        return;
    }
    if unsafe { AttachThreadInput(ours, theirs, true) }.as_bool() {
        let _ = unsafe { SetForegroundWindow(hwnd) };
        let _ = unsafe { AttachThreadInput(ours, theirs, false) };
    }
    // Parting the queues can leave this thread's focus on nothing until the next click.
    let _ = unsafe { SetFocus(Some(hwnd)) };
}

/// Asked at the moment of the click rather than remembered from a key event: a modifier held
/// down while the pointer does the work may never produce one.
#[must_use]
pub fn shift_is_down() -> bool {
    // The high bit is "down now"; the low one is the toggle, which for Shift is Caps Lock.
    (unsafe { GetKeyState(i32::from(VK_SHIFT.0)) } & (1 << 15)) != 0
}

/// Windows only lets the window that already holds the foreground give it away. The browser is
/// usually running already, so the copy we start just forwards the URL and dies — and the window
/// that does have it is a process that was never granted the right to come forward.
pub fn let_whoever_opens_next_come_forward() {
    let _ = unsafe { AllowSetForegroundWindow(ASFW_ANY) };
}

/// The clipboard is a global the whole desktop shares: it has to be opened,
/// emptied and closed, and the buffer handed over stops being ours the moment
/// `SetClipboardData` accepts it.
pub fn copy_text(text: &str) -> bool {
    let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    let bytes = std::mem::size_of_val(wide.as_slice());

    unsafe {
        if OpenClipboard(None).is_err() {
            return false;
        }
        let _ = EmptyClipboard();

        let Ok(handle) = GlobalAlloc(GMEM_MOVEABLE, bytes) else {
            let _ = CloseClipboard();
            return false;
        };
        let target = GlobalLock(handle);
        if target.is_null() {
            let _ = GlobalFree(Some(handle));
            let _ = CloseClipboard();
            return false;
        }
        std::ptr::copy_nonoverlapping(wide.as_ptr(), target.cast::<u16>(), wide.len());
        let _ = GlobalUnlock(handle);

        let given = SetClipboardData(CF_UNICODETEXT.0.into(), Some(HANDLE(handle.0)));
        if given.is_err() {
            let _ = GlobalFree(Some(handle));
            let _ = CloseClipboard();
            return false;
        }
        let _ = CloseClipboard();
        true
    }
}

/// Room for a long path: a program installed past `MAX_PATH` answered with nothing, and the
/// picker then knew no origin for a click made in it.
const LONG_PATH: usize = 32_768;

fn image_path(process: HANDLE) -> Option<String> {
    let mut buffer = vec![0u16; LONG_PATH];
    let mut size = buffer.len() as u32;
    let ok = unsafe {
        QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            windows::core::PWSTR(buffer.as_mut_ptr()),
            &mut size,
        )
    };
    ok.ok()?;
    String::from_utf16(&buffer[..size as usize]).ok()
}

/// What the program says it is, as Task Manager shows it: `Microsoft Teams` for `ms-teams.exe`.
pub(crate) fn described(program: &str) -> Option<String> {
    use windows::Win32::Storage::FileSystem::{
        GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW,
    };
    use windows::core::HSTRING;
    let program = HSTRING::from(program);
    let size = unsafe { GetFileVersionInfoSizeW(&program, None) };
    if size == 0 {
        return None;
    }
    let mut block = vec![0u32; (size as usize).div_ceil(4)];
    unsafe { GetFileVersionInfoW(&program, None, size, block.as_mut_ptr().cast()) }.ok()?;
    let words = |path: &str, bytes_each: usize| {
        let (mut at, mut length) = (std::ptr::null_mut(), 0u32);
        let found = unsafe {
            VerQueryValueW(
                block.as_ptr().cast(),
                &HSTRING::from(path),
                &raw mut at,
                &raw mut length,
            )
        };
        // The answer points inside `block`, which outlives the copy made here.
        (found.as_bool() && !at.is_null() && length > 0).then(|| unsafe {
            std::slice::from_raw_parts(at.cast::<u16>(), length as usize * bytes_each / 2).to_vec()
        })
    };
    words(r"\VarFileInfo\Translation", 1)?
        .as_chunks::<2>()
        .0
        .iter()
        .find_map(|&[language, page]| {
            let said = words(
                &format!(r"\StringFileInfo\{language:04x}{page:04x}\FileDescription"),
                2,
            )?;
            let said = String::from_utf16_lossy(&said);
            let said = said.trim_matches(|c: char| c == '\0' || c.is_whitespace());
            (!said.is_empty()).then(|| said.to_owned())
        })
}

/// The executable owning the foreground window, which is the application the
/// link was clicked in. Must be read before the picker is shown, or the answer
/// is the picker itself.
#[must_use]
pub fn foreground_process_path() -> Option<String> {
    let window = unsafe { GetForegroundWindow() };
    if window.0.is_null() {
        return None;
    }

    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(window, Some(&mut pid)) };
    if pid == 0 {
        return None;
    }

    image_path(*known(pid)?)
}

/// The pixels behind a bitmap, as RGBA. Windows hands them back bottom-up and
/// in BGRA, so both are undone here rather than by every caller.
fn bitmap_pixels(handle: HBITMAP) -> Option<(u32, u32, Vec<u8>)> {
    let mut bitmap = BITMAP::default();
    let wrote = unsafe {
        GetObjectW(
            handle.into(),
            i32::try_from(size_of::<BITMAP>()).ok()?,
            Some(std::ptr::from_mut(&mut bitmap).cast()),
        )
    };
    if wrote == 0 || bitmap.bmWidth <= 0 || bitmap.bmHeight <= 0 {
        return None;
    }

    let width = u32::try_from(bitmap.bmWidth).ok()?;
    let height = u32::try_from(bitmap.bmHeight).ok()?;
    let count = width.checked_mul(height)?.checked_mul(4)?;
    let mut header = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: u32::try_from(size_of::<BITMAPINFOHEADER>()).ok()?,
            biWidth: bitmap.bmWidth,
            // Negative height asks for top-down rows; DIBs are bottom-up otherwise.
            biHeight: -bitmap.bmHeight,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };

    let mut pixels = vec![0u8; count as usize];
    let screen = unsafe { GetDC(None) };
    if screen.is_invalid() {
        return None;
    }
    let rows = unsafe {
        GetDIBits(
            screen,
            handle,
            0,
            height,
            Some(pixels.as_mut_ptr().cast()),
            &mut header,
            DIB_RGB_COLORS,
        )
    };
    unsafe {
        ReleaseDC(None, screen);
    }
    if rows == 0 {
        return None;
    }

    let (quads, _) = pixels.as_chunks_mut::<4>();
    for px in quads {
        px.swap(0, 2);
    }
    Some((width, height, pixels))
}

fn icon_pixels(icon: HICON) -> Option<(u32, u32, Vec<u8>)> {
    let mut info = ICONINFO::default();
    unsafe { GetIconInfo(icon, &mut info) }.ok()?;
    let pixels = bitmap_pixels(info.hbmColor);
    unsafe {
        let _ = DeleteObject(info.hbmColor.into());
        let _ = DeleteObject(info.hbmMask.into());
    }
    pixels
}

/// Asks the shell for the icon at a chosen size, which reaches the high
/// resolution variants inside the executable. `SHGetFileInfoW` only ever returns
/// the 32 px one, and shrinking that into a list row loses the detail.
fn shell_image(path: &Path, side: i32) -> Option<(u32, u32, Vec<u8>)> {
    use windows::Win32::Foundation::SIZE;
    use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};
    use windows::Win32::UI::Shell::{
        IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_BIGGERSIZEOK,
    };

    let mut wide: Vec<u16> = path.as_os_str().encode_wide().collect();
    wide.push(0);

    unsafe {
        let started = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        let factory: Option<IShellItemImageFactory> =
            SHCreateItemFromParsingName(windows::core::PCWSTR(wide.as_ptr()), None).ok();
        let out = factory
            .and_then(|f| {
                f.GetImage(SIZE { cx: side, cy: side }, SIIGBF_BIGGERSIZEOK)
                    .ok()
            })
            .and_then(|handle| {
                let pixels = bitmap_pixels(handle);
                let _ = DeleteObject(handle.into());
                pixels
            });
        if started {
            CoUninitialize();
        }
        out
    }
}

/// What a package's `@{Package?ms-resource://…}` reference reads as, in the user's language.
#[must_use]
pub fn indirect_string(reference: &str) -> Option<String> {
    use windows::Win32::UI::Shell::SHLoadIndirectString;
    let mut said = [0u16; 512];
    unsafe { SHLoadIndirectString(&windows::core::HSTRING::from(reference), &mut said, None) }
        .ok()?;
    let end = said.iter().position(|&c| c == 0).unwrap_or(said.len());
    let text = String::from_utf16_lossy(&said[..end]);
    (!text.is_empty()).then_some(text)
}

/// What Windows itself shows for a class whose own keys name no application; never «Open with».
pub(crate) fn friendly_app_name(prog_id: &str) -> Option<String> {
    use windows::Win32::UI::Shell::{
        ASSOCF_INIT_IGNOREUNKNOWN, ASSOCSTR_FRIENDLYAPPNAME, AssocQueryStringW,
    };
    use windows::core::{HSTRING, PCWSTR, PWSTR};
    let (mut said, mut length) = ([0u16; 512], 512u32);
    unsafe {
        AssocQueryStringW(
            ASSOCF_INIT_IGNOREUNKNOWN,
            ASSOCSTR_FRIENDLYAPPNAME,
            &HSTRING::from(prog_id),
            PCWSTR::null(),
            Some(PWSTR(said.as_mut_ptr())),
            &raw mut length,
        )
    }
    .ok()
    .ok()?;
    let text = String::from_utf16_lossy(&said[..said.iter().position(|&c| c == 0)?]);
    (!text.trim().is_empty()).then(|| text.trim().to_owned())
}

/// The icon Explorer shows for this file, at the side asked for, as RGBA pixels.
/// `None` when the path is unreachable or carries no icon — a network drive, a
/// stripped binary.
#[must_use]
pub fn file_icon(path: &Path, side: i32) -> Option<(u32, u32, Vec<u8>)> {
    // Asked from several threads at once, the shell handed some of them no icon at all.
    static SHELL: std::sync::Mutex<()> = std::sync::Mutex::new(());
    // A message pumped during the shell call may ask again on this thread, which already holds it.
    thread_local!(static ASKING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });
    if ASKING.get() {
        return file_icon_alone(path, side);
    }
    let _one_at_a_time = SHELL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    ASKING.set(true);
    let drawn = file_icon_alone(path, side);
    ASKING.set(false);
    drawn
}

fn file_icon_alone(path: &Path, side: i32) -> Option<(u32, u32, Vec<u8>)> {
    if let Some(found) = shell_image(path, side) {
        return Some(found);
    }

    let mut wide: Vec<u16> = path.as_os_str().encode_wide().collect();
    wide.push(0);

    let mut info = SHFILEINFOW::default();
    let got = unsafe {
        SHGetFileInfoW(
            windows::core::PCWSTR(wide.as_ptr()),
            windows::Win32::Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES(0),
            Some(&mut info),
            u32::try_from(size_of::<SHFILEINFOW>()).ok()?,
            SHGFI_ICON | SHGFI_LARGEICON,
        )
    };
    if got == 0 || info.hIcon.is_invalid() {
        return None;
    }
    let pixels = icon_pixels(info.hIcon);
    unsafe {
        let _ = DestroyIcon(info.hIcon);
    }
    pixels
}

#[cfg(test)]
mod keys {
    use super::digit_behind;

    /// Slint reports the character the layout produced, so with Shift held a
    /// digit never arrives as a digit. Asking Windows which key it was is what
    /// makes Shift-to-open-privately work on any keyboard.
    #[test]
    fn a_plain_digit_is_itself() {
        for (typed, expected) in [('1', 1), ('5', 5), ('9', 9)] {
            assert_eq!(digit_behind(typed), Some(expected), "{typed}");
        }
    }

    #[test]
    fn a_letter_is_not_a_destination() {
        for typed in ['a', 'z', ' ', '0'] {
            assert_eq!(digit_behind(typed), None, "{typed}");
        }
    }

    /// Whatever this machine's layout puts on Shift+1 must resolve back to 1.
    #[test]
    fn the_shifted_face_of_a_digit_resolves_to_that_digit() {
        let shifted = ['!', '"', '@', '#', '$', '%', '&', '/', '(', ')', '='];
        let resolved: Vec<_> = shifted.iter().filter_map(|c| digit_behind(*c)).collect();
        assert!(
            !resolved.is_empty(),
            "no shifted digit resolved on this layout: the guard would be dead"
        );
        assert!(
            resolved.iter().all(|d| (1..=9).contains(d)),
            "resolved outside 1..9: {resolved:?}"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_is_told_how_to_reopen_the_resident_and_for_nothing_but_being_replaced() {
        use windows::Win32::System::Recovery::{
            RESTART_NO_CRASH, RESTART_NO_HANG, RESTART_NO_REBOOT,
        };

        reopened_with("--hushed").expect("registered");
        let (line, flags) = reopens_with();

        assert_eq!(line, "--hushed");
        assert_eq!(
            flags,
            (RESTART_NO_CRASH | RESTART_NO_HANG | RESTART_NO_REBOOT).0
        );
    }

    #[test]
    fn a_new_display_mode_or_work_area_is_a_change_of_display_and_other_settings_are_not() {
        assert!(display_changed(WM_DISPLAYCHANGE, 32));
        assert!(display_changed(
            WM_SETTINGCHANGE,
            SPI_SETWORKAREA.0 as usize
        ));
        assert!(!display_changed(
            WM_SETTINGCHANGE,
            SPI_GETHIGHCONTRAST.0 as usize
        ));
        assert!(!display_changed(WM_TIMER, SPI_SETWORKAREA.0 as usize));
    }

    #[test]
    fn a_watched_window_waits_to_look_at_its_scale_only_after_a_change_of_display() {
        use windows::Win32::UI::WindowsAndMessaging::{
            CreateWindowExW, DestroyWindow, WINDOW_EX_STYLE, WS_POPUP,
        };
        use windows::core::w;

        let hwnd = unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE::default(),
                w!("STATIC"),
                None,
                WS_POPUP,
                0,
                0,
                10,
                10,
                None,
                None,
                None,
                None,
            )
        }
        .expect("a hidden window");
        follow_the_scale(hwnd.0 as isize);
        assert!(!scale_is_stale(hwnd), "just made at its screen's scale");
        let tell = |message, wparam| unsafe {
            SendMessageW(hwnd, message, Some(WPARAM(wparam)), Some(LPARAM(0)));
        };
        let was_waiting = || unsafe { KillTimer(Some(hwnd), SCALE_WATCH) }.is_ok();

        tell(WM_SETTINGCHANGE, SPI_GETHIGHCONTRAST.0 as usize);
        assert!(!was_waiting());

        tell(WM_DISPLAYCHANGE, 32);
        assert!(was_waiting());

        tell(WM_SETTINGCHANGE, SPI_SETWORKAREA.0 as usize);
        tell(WM_TIMER, SCALE_WATCH);
        assert!(!was_waiting(), "it looks once");

        unsafe { DestroyWindow(hwnd) }.expect("closed");
    }

    #[test]
    fn a_handle_no_window_has_never_has_a_stale_scale() {
        follow_the_scale(0);
        assert!(!scale_is_stale(HWND::default()));
    }

    /// The pipe's descriptor names this account by SID; an account that cannot be named leaves
    /// the pipe with the default descriptor, readable by every account on the machine.
    #[test]
    fn the_account_this_runs_as_can_be_named() {
        let sid = super::current_user_sid().expect("a token to read");
        assert!(sid.starts_with("S-1-5-"), "{sid}");
    }

    #[test]
    fn a_link_goes_to_a_listener_as_high_as_this_copy_or_as_most_programs() {
        const LOW: u32 = 0x1000;
        const HIGH: u32 = 0x3000;
        for own in [LOW, MEDIUM, HIGH] {
            assert!(may_be_told(Some(MEDIUM), Some(own)), "{own:#x}");
            assert!(may_be_told(Some(HIGH), Some(own)), "{own:#x}");
        }
        assert!(may_be_told(Some(LOW), Some(LOW)));
        assert!(!may_be_told(Some(LOW), Some(MEDIUM)));
        assert!(!may_be_told(Some(LOW), Some(HIGH)));
        assert!(!may_be_told(None, Some(LOW)), "not read, not told");
        assert!(!may_be_told(Some(HIGH), None));
    }

    #[test]
    fn this_process_reads_its_own_level_and_the_one_of_the_same_process_by_its_number() {
        let own = integrity_of(unsafe { GetCurrentProcess() }).expect("a level");
        assert!(own >= MEDIUM, "{own:#x}");
        assert!(runs_where_most_do());
        let known = known(std::process::id()).expect("this very process");
        assert_eq!(integrity_of(*known), Some(own));
        assert_eq!(account_of(*known), current_user_sid());
        assert!(
            super::known(0).is_none(),
            "the idle process opens to nobody"
        );
    }

    #[test]
    fn the_session_this_runs_in_can_be_named() {
        assert!(super::current_session().is_some());
    }

    #[test]
    fn a_line_to_a_pipe_nobody_holds_is_refused_rather_than_waited_for() {
        assert!(!super::write_line_to_pipe(
            r"\\.\pipe\linkunbound-nobody-holds-this",
            "https://example.test/"
        ));
    }

    #[test]
    fn telling_the_shell_about_a_change_does_not_panic() {
        notify_associations_changed();
    }

    static ENDED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

    fn ended() {
        ENDED.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    }

    #[test]
    fn a_session_that_really_ends_calls_back_and_one_that_is_cancelled_does_not() {
        use std::sync::atomic::Ordering;
        use windows::Win32::UI::WindowsAndMessaging::{DestroyWindow, FindWindowW, WM_ENDSESSION};

        assert!(on_session_end(ended));
        assert!(!on_session_end(ended), "a second call must be refused");
        let window = unsafe { FindWindowW(windows::core::w!("tabear.session-end"), None) }
            .expect("the hidden window");

        unsafe { SendMessageW(window, WM_ENDSESSION, Some(WPARAM(0)), Some(LPARAM(0))) };
        assert_eq!(ENDED.load(Ordering::SeqCst), 0);

        unsafe { SendMessageW(window, WM_ENDSESSION, Some(WPARAM(1)), Some(LPARAM(0))) };
        assert_eq!(ENDED.load(Ordering::SeqCst), 1);

        unsafe { SendMessageW(window, WM_SETICON, Some(WPARAM(1)), Some(LPARAM(0))) };
        assert_eq!(ENDED.load(Ordering::SeqCst), 1);

        let _ = unsafe { DestroyWindow(window) };
    }
}

/// An app Windows offers for a type of file: the key a rule keeps for it, the name «Open with»
/// shows, where its icon is read from, and its package's family, which is never kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileApp {
    pub key: String,
    pub name: String,
    pub icon: String,
    pub package: Option<String>,
}

/// The folder the person sees as their desktop, asked of the shell: with the Desktop moved to
/// OneDrive it no longer sits under the profile.
#[must_use]
pub fn desktop() -> Option<std::path::PathBuf> {
    use windows::Win32::UI::Shell::{FOLDERID_Desktop, KF_FLAG_DEFAULT, SHGetKnownFolderPath};
    let found = unsafe { SHGetKnownFolderPath(&FOLDERID_Desktop, KF_FLAG_DEFAULT, None) }.ok()?;
    taken(found).map(std::path::PathBuf::from)
}

fn taken(text: windows::core::PWSTR) -> Option<String> {
    if text.is_null() {
        return None;
    }
    let said = unsafe { text.to_string() }.ok();
    unsafe { windows::Win32::System::Com::CoTaskMemFree(Some(text.0.cast())) };
    said.filter(|said| !said.is_empty())
}

/// COM for this errand, kept for the rest of the thread's life: torn down while another thread
/// still walks the shell's handlers, it takes the whole process with it.
fn with_com<T>(errand: impl FnOnce() -> T) -> T {
    use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
    let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    errand()
}

/// What «Open with» lists first for `extension` (with its dot): the apps Windows recommends.
fn handlers(extension: &str) -> Vec<(FileApp, windows::Win32::UI::Shell::IAssocHandler)> {
    use windows::Win32::UI::Shell::{ASSOC_FILTER_RECOMMENDED, SHAssocEnumHandlers};
    let wanted = windows::core::HSTRING::from(extension);
    let Ok(all) = (unsafe { SHAssocEnumHandlers(&wanted, ASSOC_FILTER_RECOMMENDED) }) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    // Browsers take many of these; the caller trims what is left to what a picker has room for.
    while found.len() < 40 {
        let mut one = [None];
        let mut fetched = 0u32;
        let _ = unsafe { all.Next(&mut one, Some(&raw mut fetched)) };
        let Some(handler) = one[0].take().filter(|_| fetched == 1) else {
            break;
        };
        let Some(named) = unsafe { handler.GetName() }.ok().and_then(taken) else {
            continue;
        };
        let name = unsafe { handler.GetUIName() }
            .ok()
            .and_then(taken)
            .unwrap_or_else(|| app_key(&named));
        // A packaged app names its logo in its package, `@{Package?ms-resource://…/Files/…}`;
        // a desktop one names the program its icon is in.
        let mut location = windows::core::PWSTR::null();
        let mut index = 0i32;
        let icon = unsafe { handler.GetIconLocation(&raw mut location, &raw mut index) }
            .ok()
            .and_then(|()| taken(location))
            .unwrap_or_else(|| named.clone());
        found.push((
            FileApp {
                key: app_key(&named),
                package: crate::packaged::package_of(&named),
                name,
                icon,
            },
            handler,
        ));
    }
    found
}

#[must_use]
pub fn apps_for(extension: &str) -> Vec<FileApp> {
    with_com(|| {
        handlers(extension)
            .into_iter()
            .map(|(app, _)| app)
            .collect()
    })
}

/// Through the shell, the way «Open with» does it: a packaged app has no program to start, and a
/// desktop one gets the verb and the arguments its own registration asks for.
#[must_use]
pub fn open_with(key: &str, extension: &str, path: &Path) -> bool {
    use windows::Win32::System::Com::IDataObject;
    use windows::Win32::UI::Shell::{BHID_DataObject, IShellItem, SHCreateItemFromParsingName};
    with_com(|| {
        let Some((_, handler)) = handlers(extension)
            .into_iter()
            .find(|(app, _)| app.key == key)
        else {
            return false;
        };
        let mut wide: Vec<u16> = path.as_os_str().encode_wide().collect();
        wide.push(0);
        let item: windows::core::Result<IShellItem> =
            unsafe { SHCreateItemFromParsingName(windows::core::PCWSTR(wide.as_ptr()), None) };
        let Ok(item) = item else {
            return false;
        };
        let data: windows::core::Result<IDataObject> =
            unsafe { item.BindToHandler(None, &BHID_DataObject) };
        data.is_ok_and(|data| unsafe { handler.Invoke(&data) }.is_ok())
    })
}

#[cfg(test)]
mod file_apps {
    use super::apps_for;

    /// Whatever this machine has installed, the list is well formed and never names a whole path.
    #[test]
    fn the_apps_for_a_type_come_back_named_and_keyed() {
        for app in apps_for(".png") {
            assert!(!app.name.is_empty(), "{app:?}");
            assert!(
                !app.key.contains('\\') && app.key.matches('/').count() <= 1,
                "{app:?}"
            );
        }
        assert!(apps_for(".no-such-type-here").is_empty());
    }
}
