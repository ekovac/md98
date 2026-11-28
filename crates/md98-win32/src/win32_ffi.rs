//! Minimal Win32 ANSI (`*A`) FFI declarations restricted strictly to stock Windows 98 SE exports.
//!
//! Allowed DLLs: KERNEL32.DLL, USER32.DLL, GDI32.DLL, ADVAPI32.DLL, COMDLG32.DLL, COMCTL32.DLL, RICHED20.DLL.

#![cfg(windows)]
#![allow(dead_code, non_snake_case, non_camel_case_types, clippy::upper_case_acronyms)]

use core::ffi::c_void;

pub type HWND = *mut c_void;
pub type HINSTANCE = *mut c_void;
pub type HMODULE = *mut c_void;
pub type HDC = *mut c_void;
pub type HFONT = *mut c_void;
pub type HBRUSH = *mut c_void;
pub type HPEN = *mut c_void;
pub type HBITMAP = *mut c_void;
pub type HGDIOBJ = *mut c_void;
pub type HMENU = *mut c_void;
pub type HICON = *mut c_void;
pub type HCURSOR = *mut c_void;
pub type HANDLE = *mut c_void;
pub type HKEY = *mut c_void;
pub type LSTATUS = i32;
pub type UINT = u32;
pub type DWORD = u32;
pub type WORD = u16;
pub type BOOL = i32;
pub type WPARAM = usize;
pub type LPARAM = isize;
pub type LRESULT = isize;
pub type COLORREF = u32;
pub type ATOM = u16;

pub type WNDPROC = unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT;

// Window styles
pub const WS_OVERLAPPEDWINDOW: DWORD = 0x00CF_0000;
pub const WS_POPUP: DWORD = 0x8000_0000;
pub const WS_CHILD: DWORD = 0x4000_0000;
pub const WS_VISIBLE: DWORD = 0x1000_0000;
pub const WS_VSCROLL: DWORD = 0x0020_0000;
pub const WS_HSCROLL: DWORD = 0x0010_0000;
pub const WS_BORDER: DWORD = 0x0080_0000;
pub const WS_CLIPCHILDREN: DWORD = 0x0200_0000;
pub const WS_CLIPSIBLINGS: DWORD = 0x0400_0000;
pub const WS_EX_CLIENTEDGE: DWORD = 0x0000_0200;

// RichEdit / Edit styles
pub const ES_MULTILINE: DWORD = 0x0004;
pub const ES_AUTOVSCROLL: DWORD = 0x0040;
pub const ES_AUTOHSCROLL: DWORD = 0x0080;
pub const ES_NOHIDESEL: DWORD = 0x0100;
pub const ES_WANTRETURN: DWORD = 0x1000;

// StatusBar / Toolbar styles
pub const SBARS_SIZEGRIP: DWORD = 0x0100;
pub const CCS_BOTTOM: DWORD = 0x0003;
pub const CCS_TOP: DWORD = 0x0001;
pub const TBSTYLE_FLAT: DWORD = 0x0800;
pub const TBSTYLE_TOOLTIPS: DWORD = 0x0100;
pub const TBSTATE_ENABLED: u8 = 0x04;
pub const TBSTYLE_BUTTON: u8 = 0x00;
pub const TBSTYLE_SEP: u8 = 0x01;

// Window class styles
pub const CS_HREDRAW: UINT = 0x0002;
pub const CS_VREDRAW: UINT = 0x0001;

// Messages
pub const WM_CREATE: UINT = 0x0001;
pub const WM_DESTROY: UINT = 0x0002;
pub const WM_SIZE: UINT = 0x0005;
pub const WM_SETFOCUS: UINT = 0x0007;
pub const WM_SETTEXT: UINT = 0x000C;
pub const WM_GETTEXT: UINT = 0x000D;
pub const WM_GETTEXTLENGTH: UINT = 0x000E;
pub const WM_PAINT: UINT = 0x000F;
pub const WM_CLOSE: UINT = 0x0010;
pub const WM_QUIT: UINT = 0x0012;
pub const WM_ERASEBKGND: UINT = 0x0014;
pub const WM_SETCURSOR: UINT = 0x0020;
pub const WM_SETFONT: UINT = 0x0030;
pub const WM_NOTIFY: UINT = 0x004E;
pub const WM_SETICON: UINT = 0x0080;
pub const ICON_SMALL: WPARAM = 0;
pub const ICON_BIG: WPARAM = 1;
pub const WM_KEYDOWN: UINT = 0x0100;
pub const WM_COMMAND: UINT = 0x0111;
pub const WM_TIMER: UINT = 0x0113;
pub const WM_HSCROLL: UINT = 0x0114;
pub const WM_VSCROLL: UINT = 0x0115;
pub const WM_MOUSEMOVE: UINT = 0x0200;
pub const WM_LBUTTONDOWN: UINT = 0x0201;
pub const WM_LBUTTONUP: UINT = 0x0202;
pub const WM_MOUSEWHEEL: UINT = 0x020A;
pub const WM_USER: UINT = 0x0400;

// Edit / RichEdit messages & notifications
pub const EM_GETFIRSTVISIBLELINE: UINT = 0x00CE;
pub const EM_GETLINECOUNT: UINT = 0x00BA;
pub const EM_LINEINDEX: UINT = 0x00BB;
pub const EM_LINESCROLL: UINT = 0x00B6;
pub const EM_SCROLLCARET: UINT = 0x00B7;
pub const EM_GETMODIFY: UINT = 0x00B8;
pub const EM_SETMODIFY: UINT = 0x00B9;
pub const EM_REPLACESEL: UINT = 0x00C2;
pub const EM_UNDO: UINT = 0x00C7;
pub const EM_SETMARGINS: UINT = 0x00D3;
pub const EC_LEFTMARGIN: WPARAM = 0x0001;
pub const EC_RIGHTMARGIN: WPARAM = 0x0002;
pub const WM_CUT: UINT = 0x0300;
pub const WM_COPY: UINT = 0x0301;
pub const WM_PASTE: UINT = 0x0302;
pub const EM_SETSEL: UINT = 0x00B1;
pub const EM_EXGETSEL: UINT = WM_USER + 52;
pub const EM_EXLIMITTEXT: UINT = WM_USER + 53;
pub const EM_EXLINEFROMCHAR: UINT = WM_USER + 54;
pub const EM_EXSETSEL: UINT = WM_USER + 55;
pub const EM_GETSELTEXT: UINT = WM_USER + 62;
pub const EM_SETBKGNDCOLOR: UINT = WM_USER + 67;
pub const EM_SETCHARFORMAT: UINT = WM_USER + 68;
pub const EM_SETEVENTMASK: UINT = WM_USER + 69;
pub const EM_STREAMIN: UINT = WM_USER + 73;
pub const EM_STREAMOUT: UINT = WM_USER + 74;
pub const EM_SETTEXTEX: UINT = WM_USER + 97;
pub const SF_TEXT: WPARAM = 0x0001;
pub const SF_UNICODE: WPARAM = 0x0010;
pub const SFF_SELECTION: WPARAM = 0x8000;
pub const ST_DEFAULT: DWORD = 0x0000;
pub const ST_KEEPUNDO: DWORD = 0x0001;
pub const ST_SELECTION: DWORD = 0x0002;
pub const CP_UNICODE: UINT = 1200;
pub const SCF_DEFAULT: WPARAM = 0x0000;
pub const SCF_ALL: WPARAM = 0x0004;
pub const CFM_FACE: DWORD = 0x2000_0000;
pub const CFM_SIZE: DWORD = 0x8000_0000;
pub const CFM_COLOR: DWORD = 0x4000_0000;
pub const ENM_CHANGE: LPARAM = 0x0000_0001;
pub const ENM_SCROLL: LPARAM = 0x0000_0004;
pub const ENM_SELCHANGE: LPARAM = 0x0008_0000;
pub const EN_CHANGE: u16 = 0x0300;
pub const EN_VSCROLL: u16 = 0x0602;
pub const EN_SELCHANGE: UINT = 0x0702;

// Status bar messages
pub const SB_SETPARTS: UINT = WM_USER + 4;
pub const SB_SETTEXTA: UINT = WM_USER + 1;

// Scrollbar constants
pub const SB_HORZ: i32 = 0;
pub const SB_VERT: i32 = 1;
pub const SB_LINEUP: u16 = 0;
pub const SB_LINEDOWN: u16 = 1;
pub const SB_PAGEUP: u16 = 2;
pub const SB_PAGEDOWN: u16 = 3;
pub const SB_THUMBTRACK: u16 = 5;
pub const SB_THUMBPOSITION: u16 = 4;
pub const SB_TOP: u16 = 6;
pub const SB_BOTTOM: u16 = 7;
pub const SIF_RANGE: UINT = 0x0001;
pub const SIF_PAGE: UINT = 0x0002;
pub const SIF_POS: UINT = 0x0004;
pub const SIF_TRACKPOS: UINT = 0x0010;
pub const SIF_ALL: UINT = SIF_RANGE | SIF_PAGE | SIF_POS | SIF_TRACKPOS;

// Cursors & Icons
pub const IDC_ARROW: *const u8 = 32512 as *const u8;
pub const IDC_SIZEWE: *const u8 = 32644 as *const u8;
pub const IDI_APPLICATION: *const u8 = 32512 as *const u8;
pub const IMAGE_ICON: UINT = 1;
pub const LR_DEFAULTCOLOR: UINT = 0x0000;

// ShowWindow / SetWindowPos / Menus
pub const SW_HIDE: i32 = 0;
pub const SW_SHOW: i32 = 5;
pub const SW_MAXIMIZE: i32 = 3;
pub const CW_USEDEFAULT: i32 = 0x8000_0000u32 as i32;
pub const GWL_STYLE: i32 = -16;
pub const GWL_EXSTYLE: i32 = -20;
pub const GWL_USERDATA: i32 = -21;
pub const SM_CXSCREEN: i32 = 0;
pub const SM_CYSCREEN: i32 = 1;
pub const HWND_TOP: HWND = 0 as HWND;
pub const SWP_NOSIZE: UINT = 0x0001;
pub const SWP_NOMOVE: UINT = 0x0002;
pub const SWP_NOZORDER: UINT = 0x0004;
pub const SWP_FRAMECHANGED: UINT = 0x0020;
pub const SWP_SHOWWINDOW: UINT = 0x0040;
pub const SWP_NOOWNERZORDER: UINT = 0x0200;
pub const COLOR_BTNFACE: i32 = 15;
pub const COLOR_WINDOW: i32 = 5;
pub const MF_STRING: UINT = 0x0000;
pub const MF_POPUP: UINT = 0x0010;
pub const MF_SEPARATOR: UINT = 0x0800;
pub const MF_CHECKED: UINT = 0x0008;
pub const MF_UNCHECKED: UINT = 0x0000;
pub const MF_BYCOMMAND: UINT = 0x0000;
pub const MB_OK: UINT = 0x0000;
pub const MB_YESNOCANCEL: UINT = 0x0003;
pub const MB_ICONERROR: UINT = 0x0010;
pub const MB_ICONQUESTION: UINT = 0x0020;
pub const MB_ICONINFORMATION: UINT = 0x0040;
pub const IDCANCEL: i32 = 2;
pub const IDYES: i32 = 6;
pub const IDNO: i32 = 7;

// GDI constants
pub const TRANSPARENT: i32 = 1;
pub const SRCCOPY: DWORD = 0x00CC_0020;
pub const PS_SOLID: i32 = 0;
pub const NULL_BRUSH: i32 = 5;
pub const FW_NORMAL: i32 = 400;
pub const FW_BOLD: i32 = 700;
pub const DEFAULT_CHARSET: DWORD = 1;
pub const ANSI_CHARSET: DWORD = 0;
pub const OUT_DEFAULT_PRECIS: DWORD = 0;
pub const CLIP_DEFAULT_PRECIS: DWORD = 0;
pub const DEFAULT_QUALITY: DWORD = 0;
pub const DEFAULT_PITCH: DWORD = 0;
pub const FIXED_PITCH: DWORD = 1;
pub const FF_DONTCARE: DWORD = 0;
pub const FF_MODERN: DWORD = 48;
pub const FF_SWISS: DWORD = 32;
pub const DFC_BUTTON: UINT = 4;
pub const DFCS_BUTTONCHECK: UINT = 0x0000;
pub const DFCS_CHECKED: UINT = 0x0400;
pub const LOGPIXELSY: i32 = 90;
pub const TMPF_TRUETYPE: u8 = 0x04;

// File / Common Dialog constants
pub const INVALID_HANDLE_VALUE: HANDLE = (-1isize) as HANDLE;
pub const GENERIC_READ: DWORD = 0x8000_0000;
pub const GENERIC_WRITE: DWORD = 0x4000_0000;
pub const FILE_SHARE_READ: DWORD = 0x0000_0001;
pub const OPEN_EXISTING: DWORD = 3;
pub const CREATE_ALWAYS: DWORD = 2;
pub const FILE_ATTRIBUTE_NORMAL: DWORD = 0x0000_0080;
pub const OFN_FILEMUSTEXIST: DWORD = 0x0000_1000;
pub const OFN_PATHMUSTEXIST: DWORD = 0x0000_0800;
pub const OFN_OVERWRITEPROMPT: DWORD = 0x0000_0002;
pub const OFN_HIDEREADONLY: DWORD = 0x0000_0004;
pub const ICC_BAR_CLASSES: DWORD = 0x0000_0004;

// Find / Replace common dialog flags
pub const FR_DOWN: DWORD = 0x0000_0001;
pub const FR_WHOLEWORD: DWORD = 0x0000_0002;
pub const FR_MATCHCASE: DWORD = 0x0000_0004;
pub const FR_FINDNEXT: DWORD = 0x0000_0008;
pub const FR_REPLACE: DWORD = 0x0000_0010;
pub const FR_REPLACEALL: DWORD = 0x0000_0020;
pub const FR_DIALOGTERM: DWORD = 0x0000_0040;

// ChooseFont common dialog flags
pub const CF_SCREENFONTS: DWORD = 0x0000_0001;
pub const CF_INITTOLOGFONTSTRUCT: DWORD = 0x0000_0040;
pub const CF_LIMITSIZE: DWORD = 0x0000_2000;
pub const CF_FORCEFONTEXIST: DWORD = 0x0001_0000;

// Registry constants (stock Win98 SE ADVAPI32.DLL)
pub const HKEY_CURRENT_USER: HKEY = 0x8000_0001u32 as usize as HKEY;
pub const KEY_READ: DWORD = 0x0002_0019;
pub const KEY_WRITE: DWORD = 0x0002_0006;
pub const REG_OPTION_NON_VOLATILE: DWORD = 0;
pub const REG_SZ: DWORD = 1;
pub const REG_DWORD: DWORD = 4;
pub const ERROR_SUCCESS: LSTATUS = 0;

// Virtual keys
pub const VK_CONTROL: i32 = 0x11;
pub const VK_PRIOR: usize = 0x21;
pub const VK_NEXT: usize = 0x22;
pub const VK_UP: usize = 0x26;
pub const VK_DOWN: usize = 0x28;
pub const VK_F3: usize = 0x72;
pub const VK_F11: usize = 0x7A;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct POINT {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RECT {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct SIZE {
    pub cx: i32,
    pub cy: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct WINDOWPLACEMENT {
    pub length: UINT,
    pub flags: UINT,
    pub showCmd: UINT,
    pub ptMinPosition: POINT,
    pub ptMaxPosition: POINT,
    pub rcNormalPosition: RECT,
}

#[repr(C)]
pub struct WNDCLASSA {
    pub style: UINT,
    pub lpfnWndProc: Option<WNDPROC>,
    pub cbClsExtra: i32,
    pub cbWndExtra: i32,
    pub hInstance: HINSTANCE,
    pub hIcon: HICON,
    pub hCursor: HCURSOR,
    pub hbrBackground: HBRUSH,
    pub lpszMenuName: *const u8,
    pub lpszClassName: *const u8,
}

#[repr(C)]
pub struct MSG {
    pub hwnd: HWND,
    pub message: UINT,
    pub wParam: WPARAM,
    pub lParam: LPARAM,
    pub time: DWORD,
    pub pt: POINT,
}

#[repr(C)]
pub struct PAINTSTRUCT {
    pub hdc: HDC,
    pub fErase: BOOL,
    pub rcPaint: RECT,
    pub fRestore: BOOL,
    pub fIncUpdate: BOOL,
    pub rgbReserved: [u8; 32],
}

#[repr(C)]
pub struct SCROLLINFO {
    pub cbSize: UINT,
    pub fMask: UINT,
    pub nMin: i32,
    pub nMax: i32,
    pub nPage: UINT,
    pub nPos: i32,
    pub nTrackPos: i32,
}

#[repr(C)]
pub struct LOGFONTA {
    pub lfHeight: i32,
    pub lfWidth: i32,
    pub lfEscapement: i32,
    pub lfOrientation: i32,
    pub lfWeight: i32,
    pub lfItalic: u8,
    pub lfUnderline: u8,
    pub lfStrikeOut: u8,
    pub lfCharSet: u8,
    pub lfOutPrecision: u8,
    pub lfClipPrecision: u8,
    pub lfQuality: u8,
    pub lfPitchAndFamily: u8,
    pub lfFaceName: [u8; 32],
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct CHARRANGE {
    pub cpMin: i32,
    pub cpMax: i32,
}

#[repr(C)]
pub struct NMHDR {
    pub hwndFrom: HWND,
    pub idFrom: usize,
    pub code: UINT,
}

/// Win98 SE-compatible `CHARFORMATA` (60 bytes) for `EM_SETCHARFORMAT`.
#[repr(C)]
pub struct CHARFORMATA {
    pub cbSize: UINT,
    pub dwMask: DWORD,
    pub dwEffects: DWORD,
    pub yHeight: i32,
    pub yOffset: i32,
    pub crTextColor: COLORREF,
    pub bCharSet: u8,
    pub bPitchAndFamily: u8,
    pub szFaceName: [u8; 32],
    pub _pad: [u8; 2],
}

pub type EDITSTREAMCALLBACK =
    unsafe extern "system" fn(dwCookie: usize, pbBuff: *mut u8, cb: i32, pcb: *mut i32) -> DWORD;

/// RichEdit 2.0 `EDITSTREAM` for `EM_STREAMIN` / `EM_STREAMOUT` (`SF_TEXT | SF_UNICODE`).
#[repr(C)]
pub struct EDITSTREAM {
    pub dwCookie: usize,
    pub dwError: DWORD,
    pub pfnCallback: EDITSTREAMCALLBACK,
}

/// RichEdit 3.0+ `SETTEXTEX` for `EM_SETTEXTEX` (gracefully falls back on stock RichEdit 2.0).
#[repr(C)]
pub struct SETTEXTEX {
    pub flags: DWORD,
    pub codepage: UINT,
}

/// Win32 `TEXTMETRICA` (56 bytes on 32-bit x86) for TrueType vs raster font detection.
#[repr(C)]
pub struct TEXTMETRICA {
    pub tmHeight: i32,
    pub tmAscent: i32,
    pub tmDescent: i32,
    pub tmInternalLeading: i32,
    pub tmExternalLeading: i32,
    pub tmAveCharWidth: i32,
    pub tmMaxCharWidth: i32,
    pub tmWeight: i32,
    pub tmOverhang: i32,
    pub tmDigitizedAspectX: i32,
    pub tmDigitizedAspectY: i32,
    pub tmFirstChar: u8,
    pub tmLastChar: u8,
    pub tmDefaultChar: u8,
    pub tmBreakChar: u8,
    pub tmItalic: u8,
    pub tmUnderlined: u8,
    pub tmStruckOut: u8,
    pub tmPitchAndFamily: u8,
    pub tmCharSet: u8,
    pub _pad: [u8; 3],
}

#[repr(C)]
pub struct INITCOMMONCONTROLSEX {
    pub dwSize: DWORD,
    pub dwICC: DWORD,
}

/// Win98 SE-compatible `OPENFILENAMEA` (76 bytes — pre-Win2000 size without `pvReserved`/`dwReserved`/`FlagsEx`).
#[repr(C)]
pub struct OPENFILENAMEA {
    pub lStructSize: DWORD,
    pub hwndOwner: HWND,
    pub hInstance: HINSTANCE,
    pub lpstrFilter: *const u8,
    pub lpstrCustomFilter: *mut u8,
    pub nMaxCustFilter: DWORD,
    pub nFilterIndex: DWORD,
    pub lpstrFile: *mut u8,
    pub nMaxFile: DWORD,
    pub lpstrFileTitle: *mut u8,
    pub nMaxFileTitle: DWORD,
    pub lpstrInitialDir: *const u8,
    pub lpstrTitle: *const u8,
    pub Flags: DWORD,
    pub nFileOffset: WORD,
    pub nFileExtension: WORD,
    pub lpstrDefExt: *const u8,
    pub lCustData: LPARAM,
    pub lpfnHook: *mut c_void,
    pub lpTemplateName: *const u8,
}

/// Win98 SE-compatible `FINDREPLACEA` (40 bytes).
#[repr(C)]
pub struct FINDREPLACEA {
    pub lStructSize: DWORD,
    pub hwndOwner: HWND,
    pub hInstance: HINSTANCE,
    pub Flags: DWORD,
    pub lpstrFindWhat: *mut u8,
    pub lpstrReplaceWith: *mut u8,
    pub wFindWhatLen: WORD,
    pub wReplaceWithLen: WORD,
    pub lCustData: LPARAM,
    pub lpfnHook: *mut c_void,
    pub lpTemplateName: *const u8,
}

/// Win98 SE-compatible `CHOOSEFONTA` (60 bytes on 32-bit x86).
#[repr(C)]
pub struct CHOOSEFONTA {
    pub lStructSize: DWORD,
    pub hwndOwner: HWND,
    pub hDC: HDC,
    pub lpLogFont: *mut LOGFONTA,
    pub iPointSize: i32,
    pub Flags: DWORD,
    pub rgbColors: COLORREF,
    pub lCustData: LPARAM,
    pub lpfnHook: *mut c_void,
    pub lpTemplateName: *const u8,
    pub hInstance: HINSTANCE,
    pub lpszStyle: *mut u8,
    pub nFontType: WORD,
    pub _pad: WORD,
    pub nSizeMin: i32,
    pub nSizeMax: i32,
}

#[repr(C)]
pub struct MEMORYSTATUS {
    pub dwLength: DWORD,
    pub dwMemoryLoad: DWORD,
    pub dwTotalPhys: DWORD,
    pub dwAvailPhys: DWORD,
    pub dwTotalPageFile: DWORD,
    pub dwAvailPageFile: DWORD,
    pub dwTotalVirtual: DWORD,
    pub dwAvailVirtual: DWORD,
}

#[link(name = "kernel32")]
extern "system" {
    pub fn GetModuleHandleA(lpModuleName: *const u8) -> HMODULE;
    pub fn LoadLibraryA(lpLibFileName: *const u8) -> HMODULE;
    pub fn FreeLibrary(hLibModule: HMODULE) -> BOOL;
    pub fn GetCommandLineA() -> *const u8;
    pub fn GetTickCount() -> DWORD;
    pub fn CreateFileA(
        lpFileName: *const u8,
        dwDesiredAccess: DWORD,
        dwShareMode: DWORD,
        lpSecurityAttributes: *mut c_void,
        dwCreationDisposition: DWORD,
        dwFlagsAndAttributes: DWORD,
        hTemplateFile: HANDLE,
    ) -> HANDLE;
    pub fn GetFileSize(hFile: HANDLE, lpFileSizeHigh: *mut DWORD) -> DWORD;
    pub fn ReadFile(
        hFile: HANDLE,
        lpBuffer: *mut u8,
        nNumberOfBytesToRead: DWORD,
        lpNumberOfBytesRead: *mut DWORD,
        lpOverlapped: *mut c_void,
    ) -> BOOL;
    pub fn WriteFile(
        hFile: HANDLE,
        lpBuffer: *const u8,
        nNumberOfBytesToWrite: DWORD,
        lpNumberOfBytesWritten: *mut DWORD,
        lpOverlapped: *mut c_void,
    ) -> BOOL;
    pub fn CloseHandle(hObject: HANDLE) -> BOOL;
    pub fn GlobalMemoryStatus(lpBuffer: *mut MEMORYSTATUS);
    pub fn MulDiv(nNumber: i32, nNumerator: i32, nDenominator: i32) -> i32;
}

#[link(name = "user32")]
extern "system" {
    pub fn RegisterClassA(lpWndClass: *const WNDCLASSA) -> ATOM;
    pub fn CreateWindowExA(
        dwExStyle: DWORD,
        lpClassName: *const u8,
        lpWindowName: *const u8,
        dwStyle: DWORD,
        x: i32,
        y: i32,
        nWidth: i32,
        nHeight: i32,
        hWndParent: HWND,
        hMenu: HMENU,
        hInstance: HINSTANCE,
        lpParam: *mut c_void,
    ) -> HWND;
    pub fn DefWindowProcA(hwnd: HWND, msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    pub fn ShowWindow(hwnd: HWND, nCmdShow: i32) -> BOOL;
    pub fn UpdateWindow(hwnd: HWND) -> BOOL;
    pub fn DestroyWindow(hwnd: HWND) -> BOOL;
    pub fn GetMessageA(lpMsg: *mut MSG, hwnd: HWND, wMsgFilterMin: UINT, wMsgFilterMax: UINT) -> BOOL;
    pub fn TranslateMessage(lpMsg: *const MSG) -> BOOL;
    pub fn DispatchMessageA(lpMsg: *const MSG) -> LRESULT;
    pub fn PostQuitMessage(nExitCode: i32);
    pub fn PostMessageA(hwnd: HWND, msg: UINT, wParam: WPARAM, lParam: LPARAM) -> BOOL;
    pub fn SendMessageA(hwnd: HWND, msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    pub fn GetClientRect(hwnd: HWND, lpRect: *mut RECT) -> BOOL;
    pub fn MoveWindow(hwnd: HWND, x: i32, y: i32, nWidth: i32, nHeight: i32, bRepaint: BOOL) -> BOOL;
    pub fn SetWindowPos(
        hwnd: HWND,
        hWndInsertAfter: HWND,
        x: i32,
        y: i32,
        cx: i32,
        cy: i32,
        uFlags: UINT,
    ) -> BOOL;
    pub fn GetWindowPlacement(hwnd: HWND, lpwndpl: *mut WINDOWPLACEMENT) -> BOOL;
    pub fn SetWindowPlacement(hwnd: HWND, lpwndpl: *const WINDOWPLACEMENT) -> BOOL;
    pub fn GetSystemMetrics(nIndex: i32) -> i32;
    pub fn InvalidateRect(hwnd: HWND, lpRect: *const RECT, bErase: BOOL) -> BOOL;
    pub fn BeginPaint(hwnd: HWND, lpPaint: *mut PAINTSTRUCT) -> HDC;
    pub fn EndPaint(hwnd: HWND, lpPaint: *const PAINTSTRUCT) -> BOOL;
    pub fn GetDC(hwnd: HWND) -> HDC;
    pub fn ReleaseDC(hwnd: HWND, hdc: HDC) -> i32;
    pub fn FillRect(hdc: HDC, lprc: *const RECT, hbr: HBRUSH) -> i32;
    pub fn DrawFrameControl(hdc: HDC, lprc: *mut RECT, uType: UINT, uState: UINT) -> BOOL;
    pub fn LoadCursorA(hInstance: HINSTANCE, lpCursorName: *const u8) -> HCURSOR;
    pub fn LoadIconA(hInstance: HINSTANCE, lpIconName: *const u8) -> HICON;
    pub fn LoadImageA(
        hInst: HINSTANCE,
        name: *const u8,
        typ: UINT,
        cx: i32,
        cy: i32,
        fuLoad: UINT,
    ) -> HANDLE;
    pub fn DestroyIcon(hIcon: HICON) -> BOOL;
    pub fn SetCursor(hCursor: HCURSOR) -> HCURSOR;
    pub fn SetCapture(hwnd: HWND) -> HWND;
    pub fn ReleaseCapture() -> BOOL;
    pub fn SetWindowLongA(hwnd: HWND, nIndex: i32, dwNewLong: isize) -> isize;
    pub fn GetWindowLongA(hwnd: HWND, nIndex: i32) -> isize;
    pub fn SetWindowTextA(hwnd: HWND, lpString: *const u8) -> BOOL;
    pub fn SetTimer(hwnd: HWND, nIDEvent: usize, uElapse: UINT, lpTimerFunc: *mut c_void) -> usize;
    pub fn KillTimer(hwnd: HWND, uIDEvent: usize) -> BOOL;
    pub fn SetScrollInfo(hwnd: HWND, fnBar: i32, lpsi: *const SCROLLINFO, fRedraw: BOOL) -> i32;
    pub fn GetScrollInfo(hwnd: HWND, fnBar: i32, lpsi: *mut SCROLLINFO) -> BOOL;
    pub fn CreateMenu() -> HMENU;
    pub fn CreatePopupMenu() -> HMENU;
    pub fn AppendMenuA(hMenu: HMENU, uFlags: UINT, uIDNewItem: usize, lpNewItem: *const u8) -> BOOL;
    pub fn SetMenu(hwnd: HWND, hMenu: HMENU) -> BOOL;
    pub fn DestroyMenu(hMenu: HMENU) -> BOOL;
    pub fn CheckMenuItem(hMenu: HMENU, uIDCheckItem: UINT, uCheck: UINT) -> DWORD;
    pub fn MessageBoxA(hwnd: HWND, lpText: *const u8, lpCaption: *const u8, uType: UINT) -> i32;
    pub fn SetFocus(hwnd: HWND) -> HWND;
    pub fn GetKeyState(nVirtKey: i32) -> i16;
    pub fn RegisterWindowMessageA(lpString: *const u8) -> UINT;
    pub fn IsDialogMessageA(hDlg: HWND, lpMsg: *const MSG) -> BOOL;
}

#[link(name = "gdi32")]
extern "system" {
    pub fn CreateCompatibleDC(hdc: HDC) -> HDC;
    pub fn DeleteDC(hdc: HDC) -> BOOL;
    pub fn CreateCompatibleBitmap(hdc: HDC, cx: i32, cy: i32) -> HBITMAP;
    pub fn SelectObject(hdc: HDC, h: HGDIOBJ) -> HGDIOBJ;
    pub fn DeleteObject(ho: HGDIOBJ) -> BOOL;
    pub fn GetStockObject(i: i32) -> HGDIOBJ;
    pub fn BitBlt(
        hdcDest: HDC,
        x: i32,
        y: i32,
        cx: i32,
        cy: i32,
        hdcSrc: HDC,
        x1: i32,
        y1: i32,
        rop: DWORD,
    ) -> BOOL;
    pub fn CreateFontIndirectA(lplf: *const LOGFONTA) -> HFONT;
    pub fn CreateSolidBrush(color: COLORREF) -> HBRUSH;
    pub fn CreatePen(iStyle: i32, cWidth: i32, color: COLORREF) -> HPEN;
    pub fn SetTextColor(hdc: HDC, color: COLORREF) -> COLORREF;
    pub fn SetBkMode(hdc: HDC, mode: i32) -> i32;
    pub fn TextOutA(hdc: HDC, x: i32, y: i32, lpString: *const u8, c: i32) -> BOOL;
    pub fn TextOutW(hdc: HDC, x: i32, y: i32, lpString: *const u16, c: i32) -> BOOL;
    pub fn GetTextExtentExPointA(
        hdc: HDC,
        lpszString: *const u8,
        cchString: i32,
        nMaxExtent: i32,
        lpnFit: *mut i32,
        lpnDx: *mut i32,
        lpSize: *mut SIZE,
    ) -> BOOL;
    pub fn GetTextExtentPoint32W(
        hdc: HDC,
        lpString: *const u16,
        c: i32,
        psizl: *mut SIZE,
    ) -> BOOL;
    pub fn GetTextMetricsA(hdc: HDC, lptm: *mut TEXTMETRICA) -> BOOL;
    pub fn MoveToEx(hdc: HDC, x: i32, y: i32, lppt: *mut POINT) -> BOOL;
    pub fn LineTo(hdc: HDC, x: i32, y: i32) -> BOOL;
    pub fn Rectangle(hdc: HDC, left: i32, top: i32, right: i32, bottom: i32) -> BOOL;
    pub fn GetDeviceCaps(hdc: HDC, index: i32) -> i32;
}

#[link(name = "comdlg32")]
extern "system" {
    pub fn GetOpenFileNameA(lpofn: *mut OPENFILENAMEA) -> BOOL;
    pub fn GetSaveFileNameA(lpofn: *mut OPENFILENAMEA) -> BOOL;
    pub fn FindTextA(lpfr: *mut FINDREPLACEA) -> HWND;
    pub fn ReplaceTextA(lpfr: *mut FINDREPLACEA) -> HWND;
    pub fn ChooseFontA(lpcf: *mut CHOOSEFONTA) -> BOOL;
}

#[link(name = "comctl32")]
extern "system" {
    pub fn InitCommonControlsEx(lpInitCtrls: *const INITCOMMONCONTROLSEX) -> BOOL;
}

#[link(name = "advapi32")]
extern "system" {
    pub fn RegCreateKeyExA(
        hKey: HKEY,
        lpSubKey: *const u8,
        Reserved: DWORD,
        lpClass: *const u8,
        dwOptions: DWORD,
        samDesired: DWORD,
        lpSecurityAttributes: *mut c_void,
        phkResult: *mut HKEY,
        lpdwDisposition: *mut DWORD,
    ) -> LSTATUS;
    pub fn RegOpenKeyExA(
        hKey: HKEY,
        lpSubKey: *const u8,
        ulOptions: DWORD,
        samDesired: DWORD,
        phkResult: *mut HKEY,
    ) -> LSTATUS;
    pub fn RegQueryValueExA(
        hKey: HKEY,
        lpValueName: *const u8,
        lpReserved: *mut DWORD,
        lpType: *mut DWORD,
        lpData: *mut u8,
        lpcbData: *mut DWORD,
    ) -> LSTATUS;
    pub fn RegSetValueExA(
        hKey: HKEY,
        lpValueName: *const u8,
        Reserved: DWORD,
        dwType: DWORD,
        lpData: *const u8,
        cbData: DWORD,
    ) -> LSTATUS;
    pub fn RegCloseKey(hKey: HKEY) -> LSTATUS;
}

#[inline]
pub fn loword(l: usize) -> u16 {
    (l & 0xFFFF) as u16
}

#[inline]
pub fn hiword(l: usize) -> u16 {
    ((l >> 16) & 0xFFFF) as u16
}

#[inline]
pub fn get_x_lparam(lp: LPARAM) -> i32 {
    (lp as u32 & 0xFFFF) as i16 as i32
}

#[inline]
pub fn get_y_lparam(lp: LPARAM) -> i32 {
    ((lp as u32 >> 16) & 0xFFFF) as i16 as i32
}
