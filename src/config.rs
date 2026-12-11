//! The settings dialog (`/c`).
//!
//! Built by hand from standard Windows controls rather than from a dialog
//! resource, for two reasons: it needs no resource compiler, and the layout
//! can be generated from the saver's `Def` table - one row per setting - so adding
//! a setting never means editing a dialog template.
//!
//! Each slider row is three controls: a label, a trackbar (slider), and a
//! readout showing the current value. A toggle is a single checkbox.
//! Controls are found by ID rather than kept in variables:
//!
//!   SLIDER_BASE + n    the trackbar or checkbox for setting n
//!   READOUT_BASE + n   the value text for setting n
//!
//! A saver with a help page (`Spec::help`) also gets a Help button, which
//! opens the page in a window of its own: the text in a read-only,
//! scrollable box, so it can be read beside the dialog, scrolled with the
//! keyboard or the wheel, and copied from.

use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::OnceLock;

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, SIZE, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    CreateFontIndirectW, DeleteObject, GetDC, GetStockObject, GetTextExtentPoint32W, ReleaseDC, SelectObject, SetBkColor,
    COLOR_BTNFACE, HDC, HFONT, WHITE_BRUSH,
};
use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, LoadLibraryW};
use windows_sys::Win32::UI::Controls::{
    InitCommonControlsEx, EM_SCROLLCARET, EM_SETSEL, ICC_BAR_CLASSES, INITCOMMONCONTROLSEX, TBM_SETPAGESIZE,
    TBM_SETPOS, TBM_SETRANGEMAX, TBM_SETRANGEMIN, TBS_HORZ, TBS_NOTICKS,
};
use windows_sys::Win32::UI::HiDpi::GetDpiForSystem;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{EnableWindow, SetFocus};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::i18n;
use crate::settings::{Kind, Settings};
use crate::{wide, Spec};

const CLASS_NAME: &str = "RetroSaverSettings";
const HELP_CLASS_NAME: &str = "RetroSaverHelp";

// "Where is the slider now?" The bindings crate happens to omit this one
// trackbar message; its value is WM_USER, per the Windows SDK (commctrl.h).
const TBM_GETPOS: u32 = WM_USER;

const SLIDER_BASE: i32 = 100;
const READOUT_BASE: i32 = 200;
// IDOK (1) and IDCANCEL (2) are what Enter and Esc send automatically.
const ID_OK: i32 = 1;
const ID_CANCEL: i32 = 2;
const ID_DEFAULTS: i32 = 3;
const ID_HELP: i32 = 4;
/// The help window's text box.
const ID_HELP_TEXT: i32 = 5;

/// The help window's client size, in pixels at 100% scaling.
const HELP_W: i32 = 640;
const HELP_H: i32 = 620;

// Layout, in pixels at 100% scaling. `scale()` converts for the real DPI.
const MARGIN: i32 = 18;
const SLIDER_W: i32 = 240;
const ROW_H: i32 = 36;
const BUTTON_H: i32 = 28;
// The narrowest the label column, readout column and buttons may be. Each
// grows to fit its longest text in the language in use (see `Layout`):
// German and Russian labels, for one, run longer than English.
const LABEL_MIN_W: i32 = 122;
const READOUT_MIN_W: i32 = 74;
const BUTTON_MIN_W: i32 = 88;

/// The widths that depend on the words, measured once in the dialog font.
#[derive(Clone, Copy)]
struct Layout {
    label_w: i32,
    readout_w: i32,
    button_w: i32,
}

static LAYOUT: OnceLock<Layout> = OnceLock::new();

fn layout() -> Layout {
    *LAYOUT.get().expect("config::run measures the layout before any window exists")
}

/// The saver's name in translation keys: the last part of its registry
/// key, e.g. "LunarOrbit".
fn saver_id() -> &'static str {
    spec().registry_key.rsplit('\\').next().unwrap_or("")
}

/// A setting's label in the language in use (`<saver>.label.<key>`),
/// or the English in its `Def` when there is no translation for it.
fn label(def: &crate::settings::Def) -> &'static str {
    i18n::tr(&format!("{}.label.{}", saver_id(), def.key), def.label)
}

/// A dialog word in the language in use.
fn word(key: &str, english: &'static str) -> &'static str {
    i18n::tr(&format!("dialog.{key}"), english)
}

/// Measure the words in the dialog font and work out the widths.
unsafe fn measure_layout(font: HFONT) -> Layout {
    let dc = GetDC(std::ptr::null_mut());
    let old = SelectObject(dc, font);
    let dpi = GetDpiForSystem().max(96) as i32;
    // Width of a piece of text in 100%-scale pixels (rounded up).
    let width = |text: &str| {
        let text: Vec<u16> = text.encode_utf16().collect();
        let mut size = SIZE { cx: 0, cy: 0 };
        GetTextExtentPoint32W(dc, text.as_ptr(), text.len() as i32, &mut size);
        (size.cx * 96 + dpi - 1) / dpi
    };
    let defs = spec().defs;
    let mut label_w = LABEL_MIN_W;
    let mut readout_w = READOUT_MIN_W;
    let mut toggle_w = 0;
    for def in defs {
        if matches!(def.kind, Kind::Toggle) {
            // The box and its gap come before the text.
            toggle_w = toggle_w.max(width(label(def)) + 24);
            continue;
        }
        label_w = label_w.max(width(label(def)) + 10);
        // Every value a short slider can take, or a spread of a long one's.
        let step = ((def.max - def.min) / 120).max(1);
        let values = (def.min..=def.max).step_by(step as usize).chain([def.min, def.max, def.default]);
        for value in values {
            readout_w = readout_w.max(width(&def.describe(value)) + 6);
        }
    }
    // A checkbox spans the label and slider columns.
    label_w = label_w.max(toggle_w - SLIDER_W);
    let buttons = [word("defaults", "Defaults"), word("help", "Help"), word("ok", "OK"), word("cancel", "Cancel")];
    let button_w = buttons.iter().map(|b| width(b) + 24).max().unwrap_or(0).max(BUTTON_MIN_W);
    SelectObject(dc, old);
    ReleaseDC(std::ptr::null_mut(), dc);
    Layout { label_w, readout_w, button_w }
}
const GAP: i32 = 8;
/// Height of the credit strip above the buttons (`Spec::credit`): room for
/// three wrapped lines of dialog text.
const CREDIT_H: i32 = 52;

/// Which screensaver this dialog is configuring. Set once in `run`; the
/// window procedure is a plain callback and has no other way to be told.
static SPEC: OnceLock<&'static Spec> = OnceLock::new();

fn spec() -> &'static Spec {
    SPEC.get().expect("config::run sets SPEC before any window exists")
}

/// The saved settings, or defaults where nothing is saved.
fn saved() -> Settings {
    Settings::load(spec().defs, spec().registry_key)
}

fn defaults() -> Settings {
    Settings::defaults(spec().defs, spec().registry_key)
}

/// The window that launched us (Screen Saver Settings), disabled while this
/// dialog is open so it behaves as a modal dialog. 0 when there is none.
static OWNER: AtomicIsize = AtomicIsize::new(0);
/// The dialog font, kept so it can be deleted on close.
static FONT: AtomicIsize = AtomicIsize::new(0);
/// The settings dialog itself, for the help window to give focus back to.
static DIALOG: AtomicIsize = AtomicIsize::new(0);
/// The help window while it is open, 0 otherwise: there is only ever one,
/// and the message loop needs it for Tab, Enter and Esc to work in it.
static HELP: AtomicIsize = AtomicIsize::new(0);
/// Whether the help page's text box is the rich one (formatted) or the
/// plain one (the fallback).
static RICH: AtomicBool = AtomicBool::new(false);

/// The rich text box's "set text" message and its settings (richedit.h).
const EM_SETTEXTEX: u32 = WM_USER + 97;
#[repr(C)]
struct SetTextEx {
    flags: u32,
    codepage: u32,
}

// Edit-box margins (winuser.h); the bindings keep them with the controls.
const EM_SETMARGINS: u32 = 0x00D3;
const EC_LEFTMARGIN: u32 = 0x0001;
const EC_RIGHTMARGIN: u32 = 0x0002;

/// Convert 100%-scale pixels to real pixels for the system's DPI setting.
fn scale(px: i32) -> i32 {
    // 96 DPI is Windows' definition of 100% scaling.
    px * unsafe { GetDpiForSystem() } as i32 / 96
}

unsafe fn child(
    parent: HWND,
    class: &str,
    text: &str,
    style: u32,
    rect: (i32, i32, i32, i32),
    id: i32,
) -> HWND {
    let class = wide(class);
    let text = wide(text);
    let (x, y, w, h) = rect;
    let hwnd = CreateWindowExW(
        0,
        class.as_ptr(),
        text.as_ptr(),
        style | WS_CHILD | WS_VISIBLE,
        scale(x), scale(y), scale(w), scale(h),
        parent,
        // For a child window this parameter is its control ID, not a menu.
        id as isize as HMENU,
        GetModuleHandleW(std::ptr::null()),
        std::ptr::null(),
    );
    // New controls default to the chunky 1980s system font; give them the
    // same font as the rest of Windows' dialogs.
    SendMessageW(hwnd, WM_SETFONT, FONT.load(Ordering::Relaxed) as WPARAM, 1);
    hwnd
}

/// Create every control. Called once, when the dialog window is created.
unsafe fn build(hwnd: HWND) {
    let Layout { label_w, readout_w, button_w } = layout();
    let slider_x = MARGIN + label_w;
    let readout_x = slider_x + SLIDER_W + GAP;

    for (index, def) in spec().defs.iter().enumerate() {
        let y = MARGIN + index as i32 * ROW_H;
        let id = SLIDER_BASE + index as i32;

        if matches!(def.kind, Kind::Toggle) {
            child(
                hwnd, "BUTTON", label(def),
                BS_AUTOCHECKBOX as u32 | WS_TABSTOP,
                (MARGIN, y + 2, label_w + SLIDER_W, 22),
                id,
            );
            continue;
        }

        child(hwnd, "STATIC", label(def), 0, (MARGIN, y + 5, label_w, 20), -1);
        let slider = child(
            hwnd, "msctls_trackbar32", "",
            TBS_HORZ | TBS_NOTICKS | WS_TABSTOP,
            (slider_x, y, SLIDER_W, 28),
            id,
        );
        SendMessageW(slider, TBM_SETRANGEMIN, 0, def.min as LPARAM);
        SendMessageW(slider, TBM_SETRANGEMAX, 0, def.max as LPARAM);
        // Page Up / Page Down and clicks on the track move a tenth of the way.
        SendMessageW(slider, TBM_SETPAGESIZE, 0, ((def.max - def.min) / 10).max(1) as LPARAM);
        child(hwnd, "STATIC", "", 0, (readout_x, y + 5, readout_w, 20), READOUT_BASE + index as i32);
    }

    let (client_w, client_h) = client_size();
    let y = client_h - MARGIN - BUTTON_H;
    // Whose data or artwork this is, on the dialog itself: a plain label,
    // wrapped across the dialog's width (a STATIC control wraps by itself).
    if let Some(credit) = credit_text() {
        child(hwnd, "STATIC", credit, 0, (MARGIN, y - GAP - CREDIT_H, client_w - MARGIN * 2, CREDIT_H), -1);
    }
    child(hwnd, "BUTTON", word("defaults", "Defaults"), WS_TABSTOP, (MARGIN, y, button_w, BUTTON_H), ID_DEFAULTS);
    if help_text().is_some() {
        child(hwnd, "BUTTON", word("help", "Help"), WS_TABSTOP, (MARGIN + button_w + GAP, y, button_w, BUTTON_H), ID_HELP);
    }
    child(
        hwnd, "BUTTON", word("cancel", "Cancel"), WS_TABSTOP,
        (client_w - MARGIN - button_w, y, button_w, BUTTON_H),
        ID_CANCEL,
    );
    let ok = child(
        hwnd, "BUTTON", word("ok", "OK"),
        BS_DEFPUSHBUTTON as u32 | WS_TABSTOP,
        (client_w - MARGIN - button_w * 2 - GAP, y, button_w, BUTTON_H),
        ID_OK,
    );

    show(hwnd, &saved());
    SetFocus(ok);
}

/// The saver's credit line in the language in use, if it has one.
fn credit_text() -> Option<&'static str> {
    spec().credit.map(|key| i18n::tr(key, "")).filter(|text| !text.is_empty())
}

/// The saver's help page (markup) in the language in use, if it has one.
fn help_text() -> Option<&'static str> {
    spec().help.map(|key| i18n::tr(key, "")).filter(|text| !text.trim().is_empty())
}

/// Dialog client size at 100% scaling.
fn client_size() -> (i32, i32) {
    let Layout { label_w, readout_w, button_w } = layout();
    // Wide enough for the columns, and for the buttons: two at each side.
    let w = (MARGIN * 2 + label_w + SLIDER_W + GAP + readout_w).max(MARGIN * 2 + button_w * 4 + GAP * 4);
    let credit = if credit_text().is_some() { CREDIT_H + GAP } else { 0 };
    let h = MARGIN + spec().defs.len() as i32 * ROW_H + GAP + credit + BUTTON_H + MARGIN;
    (w, h)
}

unsafe fn update_readout(hwnd: HWND, index: usize, value: u32) {
    let text = wide(&spec().defs[index].describe(value));
    SetWindowTextW(GetDlgItem(hwnd, READOUT_BASE + index as i32), text.as_ptr());
}

/// Put a set of values into the controls.
unsafe fn show(hwnd: HWND, settings: &Settings) {
    for (index, def) in spec().defs.iter().enumerate() {
        let control = GetDlgItem(hwnd, SLIDER_BASE + index as i32);
        let value = settings.get(index);
        if matches!(def.kind, Kind::Toggle) {
            SendMessageW(control, BM_SETCHECK, (value != 0) as WPARAM, 0);
        } else {
            // wparam 1 = redraw the slider at its new position.
            SendMessageW(control, TBM_SETPOS, 1, value as LPARAM);
            update_readout(hwnd, index, value);
        }
    }
}

/// Read the values back out of the controls.
unsafe fn collect(hwnd: HWND) -> Settings {
    let mut settings = defaults();
    for (index, def) in spec().defs.iter().enumerate() {
        let control = GetDlgItem(hwnd, SLIDER_BASE + index as i32);
        let value = if matches!(def.kind, Kind::Toggle) {
            SendMessageW(control, BM_GETCHECK, 0, 0) as u32 // 1 when ticked
        } else {
            SendMessageW(control, TBM_GETPOS, 0, 0) as u32
        };
        settings.set(index, value);
    }
    settings
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_CREATE => {
            build(hwnd);
            0
        }

        // A slider moved. lparam is the slider's own window handle.
        WM_HSCROLL => {
            let slider = lparam as HWND;
            let index = GetDlgCtrlID(slider) - SLIDER_BASE;
            if (0..spec().defs.len() as i32).contains(&index) {
                let value = SendMessageW(slider, TBM_GETPOS, 0, 0) as u32;
                update_readout(hwnd, index as usize, value);
            }
            0
        }

        // A button was pressed. The low 16 bits of wparam are its ID.
        WM_COMMAND => {
            match (wparam & 0xFFFF) as i32 {
                ID_OK => {
                    collect(hwnd).save();
                    DestroyWindow(hwnd);
                }
                ID_CANCEL => {
                    DestroyWindow(hwnd);
                }
                // Defaults only changes what is shown; nothing is saved
                // until OK, so Cancel still backs out of it.
                ID_DEFAULTS => show(hwnd, &defaults()),
                ID_HELP => open_help(hwnd),
                _ => {}
            }
            0
        }

        WM_CLOSE => {
            DestroyWindow(hwnd);
            0
        }

        WM_DESTROY => {
            // Give the launching window back to the user before we vanish,
            // otherwise Windows activates some unrelated window instead.
            let owner = OWNER.load(Ordering::Relaxed) as HWND;
            if !owner.is_null() {
                EnableWindow(owner, 1);
                SetForegroundWindow(owner);
            }
            DeleteObject(FONT.swap(0, Ordering::Relaxed) as HFONT);
            PostQuitMessage(0);
            0
        }

        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

// ---------------------------------------------------------------------------
// The help window
// ---------------------------------------------------------------------------

// THE HELP PAGE'S MARKUP
// ----------------------
// A saver writes its help page (`Spec::help`) in a tiny markup, one line
// per element, so the text stays readable in the source:
//
//   # Title                 the page's title, large and bold
//   ## Heading | detail     a section heading, bold and coloured; the part
//                           after " | " (a setting's range and default) is
//                           shown beside it, smaller and grey
//   - Term: text            a bullet point, hanging-indented; the part
//                           before the first ": " is bold
//   anything else           a paragraph
//   (blank lines)           ignored: spacing comes from the elements
//
// It is shown as rich text (RTF, which Windows' rich text box reads
// natively). If the rich text box cannot be had, the same page is shown as
// plain text instead (`help_plain`).

/// Escape text for RTF: backslash and braces are its control characters,
/// and anything outside ASCII is written as a Unicode escape.
fn rtf_escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '{' => out.push_str("\\{"),
            '}' => out.push_str("\\}"),
            c if c.is_ascii() => out.push(c),
            c => {
                // RTF's \u takes a signed 16-bit number per UTF-16 unit,
                // followed by a stand-in for readers that do not know it.
                let mut units = [0u16; 2];
                for unit in c.encode_utf16(&mut units) {
                    out.push_str(&format!("\\u{}?", *unit as i16));
                }
            }
        }
    }
    out
}

/// Split a bullet into its bold term and the rest, at the first ": ".
fn bullet_parts(text: &str) -> (Option<&str>, &str) {
    match text.split_once(": ") {
        Some((term, rest)) => (Some(term), rest),
        None => (None, text),
    }
}

/// The help page as RTF. Sizes are in half-points (RTF's unit): title 16 pt,
/// headings 12 pt, text 10 pt, details 9 pt. Colours: near-black text, a
/// deep blue for headings, grey for details.
fn help_rtf(markup: &str) -> String {
    let mut out = String::from(
        "{\\rtf1\\ansi\\deff0{\\fonttbl{\\f0 Segoe UI;}}\
         {\\colortbl;\\red30\\green30\\blue30;\\red20\\green70\\blue125;\\red110\\green110\\blue110;}\
         \\viewkind4\\uc1 ",
    );
    for line in markup.trim().lines().map(str::trim_end) {
        if line.is_empty() {
            continue;
        }
        if let Some(title) = line.strip_prefix("# ") {
            out.push_str(&format!("\\pard\\sa200\\cf2\\b\\fs32 {}\\b0\\par\n", rtf_escape(title)));
        } else if let Some(heading) = line.strip_prefix("## ") {
            let (name, detail) = heading.split_once(" | ").map_or((heading, None), |(n, d)| (n, Some(d)));
            // \keepn keeps a heading on the same screen as what follows it.
            out.push_str(&format!("\\pard\\keepn\\sb280\\sa80\\cf2\\b\\fs24 {}\\b0", rtf_escape(name)));
            if let Some(detail) = detail {
                out.push_str(&format!("\\cf3\\fs18   {}", rtf_escape(detail)));
            }
            out.push_str("\\par\n");
        } else if let Some(bullet) = line.strip_prefix("- ") {
            // A hanging indent: the bullet at 0.15 inch, the text (and its
            // wrapped lines) at 0.35 inch. RTF measures in twips, 1/1440 inch.
            out.push_str("\\pard\\fi-288\\li504\\tx504\\sa60\\cf1\\fs20 \\bullet\\tab ");
            match bullet_parts(bullet) {
                (Some(term), rest) => out.push_str(&format!("\\b {}:\\b0  {}", rtf_escape(term), rtf_escape(rest))),
                (None, rest) => out.push_str(&rtf_escape(rest)),
            }
            out.push_str("\\par\n");
        } else {
            out.push_str(&format!("\\pard\\sa100\\cf1\\fs20 {}\\par\n", rtf_escape(line)));
        }
    }
    out.push('}');
    out
}

/// The help page as plain text, for when the rich text box is missing:
/// the title and headings in capitals with a blank line before each, the
/// details in brackets, bullets indented. Lines end "\r\n", which is what
/// a plain Windows text box needs (a bare "\n" shows as nothing).
fn help_plain(markup: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    for line in markup.trim().lines().map(str::trim_end) {
        if line.is_empty() {
            continue;
        }
        if let Some(title) = line.strip_prefix("# ") {
            out.push(title.to_uppercase());
        } else if let Some(heading) = line.strip_prefix("## ") {
            out.push(String::new());
            out.push(match heading.split_once(" | ") {
                Some((name, detail)) => format!("{}   ({detail})", name.to_uppercase()),
                None => heading.to_uppercase(),
            });
        } else if let Some(bullet) = line.strip_prefix("- ") {
            out.push(format!("   *  {bullet}"));
        } else {
            out.push(line.to_string());
        }
    }
    out.join("\r\n")
}

/// The rich text box lives in its own library, loaded the first time the
/// help page is opened. `true` if it could be.
fn rich_text_available() -> bool {
    static LOADED: OnceLock<bool> = OnceLock::new();
    *LOADED.get_or_init(|| {
        let name = wide("Msftedit.dll");
        // SAFETY: a null-terminated name; the library stays loaded for the
        // life of the program, which is what its window class needs.
        !unsafe { LoadLibraryW(name.as_ptr()) }.is_null()
    })
}

/// The class name of the rich text box Msftedit.dll provides.
const RICH_TEXT_CLASS: &str = "RICHEDIT50W";

/// Open the help window beside the dialog, or bring it forward if it is
/// already open.
unsafe fn open_help(dialog: HWND) {
    let Some(text) = help_text() else { return };
    let open = HELP.load(Ordering::Relaxed) as HWND;
    if !open.is_null() {
        SetForegroundWindow(open);
        return;
    }
    // Centred over the dialog, at the size asked for.
    let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU;
    let mut rect = RECT { left: 0, top: 0, right: scale(HELP_W), bottom: scale(HELP_H) };
    AdjustWindowRectEx(&mut rect, style, 0, 0);
    let (w, h) = (rect.right - rect.left, rect.bottom - rect.top);
    let mut owner = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    GetWindowRect(dialog, &mut owner);
    let x = (owner.left + owner.right - w) / 2;
    let y = ((owner.top + owner.bottom - h) / 2).max(0);

    let class_name = wide(HELP_CLASS_NAME);
    let title = wide(&i18n::fill(word("help_title", "{name} Help"), &[("name", spec().title)]));
    let help = CreateWindowExW(
        0,
        class_name.as_ptr(),
        title.as_ptr(),
        style,
        x, y, w, h,
        // Owned by the dialog: it stays above it and goes when it goes.
        dialog,
        std::ptr::null_mut(),
        GetModuleHandleW(std::ptr::null()),
        std::ptr::null(),
    );
    if help.is_null() {
        return;
    }
    HELP.store(help as isize, Ordering::Relaxed);
    let page = GetDlgItem(help, ID_HELP_TEXT);
    if RICH.load(Ordering::Relaxed) {
        // The rich text box reads RTF only through its own message,
        // EM_SETTEXTEX, as 8-bit text: given as ordinary window text it
        // shows the codes themselves. The RTF is pure ASCII (`rtf_escape`
        // writes anything else as a code), so the code page is moot.
        let mut rtf = help_rtf(text).into_bytes();
        rtf.push(0);
        let how = SetTextEx { flags: 0, codepage: 0 }; // ST_DEFAULT, CP_ACP
        SendMessageW(page, EM_SETTEXTEX, &how as *const SetTextEx as WPARAM, rtf.as_ptr() as LPARAM);
    } else {
        let plain = wide(&help_plain(text));
        SetWindowTextW(page, plain.as_ptr());
    }
    // Setting the text leaves the box scrolled to its end; start at the top.
    SendMessageW(page, EM_SETSEL, 0, 0);
    SendMessageW(page, EM_SCROLLCARET, 0, 0);
    ShowWindow(help, SW_SHOW);
    SetFocus(GetDlgItem(help, ID_OK));
}

unsafe extern "system" fn help_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_CREATE => {
            let box_h = HELP_H - MARGIN * 2 - GAP - BUTTON_H;
            let style = (ES_MULTILINE | ES_READONLY | ES_AUTOVSCROLL) as u32 | WS_VSCROLL | WS_BORDER | WS_TABSTOP;
            let rect = (MARGIN, MARGIN, HELP_W - MARGIN * 2, box_h);
            // The rich text box if Windows has it (every supported version
            // does), the plain one if not.
            let mut page = std::ptr::null_mut();
            if rich_text_available() {
                page = child(hwnd, RICH_TEXT_CLASS, "", style, rect, ID_HELP_TEXT);
            }
            RICH.store(!page.is_null(), Ordering::Relaxed);
            if page.is_null() {
                page = child(hwnd, "EDIT", "", style, rect, ID_HELP_TEXT);
            }
            // A little room between the text and the box's edges.
            let margin = scale(10) as usize;
            SendMessageW(page, EM_SETMARGINS, (EC_LEFTMARGIN | EC_RIGHTMARGIN) as WPARAM, (margin | (margin << 16)) as LPARAM);
            let close = child(
                hwnd, "BUTTON", word("close", "Close"),
                BS_DEFPUSHBUTTON as u32 | WS_TABSTOP,
                (HELP_W - MARGIN - layout().button_w, HELP_H - MARGIN - BUTTON_H, layout().button_w, BUTTON_H),
                ID_OK,
            );
            // Focus on Close, not the text: a read-only box given focus
            // selects all its text, which looks like something happened.
            SetFocus(close);
            0
        }

        // A read-only text box draws on the dialog grey; a page to read is
        // easier on white.
        WM_CTLCOLORSTATIC => {
            SetBkColor(wparam as HDC, 0x00FF_FFFF);
            GetStockObject(WHITE_BRUSH) as LRESULT
        }

        // Close, Enter or Esc.
        WM_COMMAND if matches!((wparam & 0xFFFF) as i32, ID_OK | ID_CANCEL) => {
            DestroyWindow(hwnd);
            0
        }

        WM_CLOSE => {
            DestroyWindow(hwnd);
            0
        }

        WM_DESTROY => {
            // Only this window goes; the settings dialog carries on.
            HELP.store(0, Ordering::Relaxed);
            let dialog = DIALOG.load(Ordering::Relaxed) as HWND;
            if !dialog.is_null() {
                SetForegroundWindow(dialog);
            }
            0
        }

        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

/// Show the settings dialog and return when it is closed.
pub fn run(spec: &'static Spec, owner: isize) {
    let _ = SPEC.set(spec);
    unsafe {
        // The slider control lives in the common controls library, which
        // must be told which control families we intend to use.
        let init = INITCOMMONCONTROLSEX {
            dwSize: std::mem::size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_BAR_CLASSES,
        };
        InitCommonControlsEx(&init);

        // The font Windows uses for message boxes - Segoe UI on a stock
        // system, already sized for the current DPI.
        let mut metrics: NONCLIENTMETRICSW = std::mem::zeroed();
        metrics.cbSize = std::mem::size_of::<NONCLIENTMETRICSW>() as u32;
        SystemParametersInfoW(
            SPI_GETNONCLIENTMETRICS,
            metrics.cbSize,
            &mut metrics as *mut _ as *mut _,
            0,
        );
        let font = CreateFontIndirectW(&metrics.lfMessageFont);
        FONT.store(font as isize, Ordering::Relaxed);
        // The column and button widths depend on the words in the language
        // in use; measure them now, before the window's size is worked out.
        let _ = LAYOUT.set(measure_layout(font));

        let instance = GetModuleHandleW(std::ptr::null());
        let class_name = wide(CLASS_NAME);
        let class = WNDCLASSW {
            style: 0,
            lpfnWndProc: Some(wndproc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: instance,
            hIcon: std::ptr::null_mut(),
            hCursor: LoadCursorW(std::ptr::null_mut(), IDC_ARROW),
            // The standard dialog grey. The "+ 1" is a Win32 quirk: system
            // colour indexes are offset by one when used as a class brush.
            hbrBackground: (COLOR_BTNFACE + 1) as isize as _,
            lpszMenuName: std::ptr::null(),
            lpszClassName: class_name.as_ptr(),
        };
        RegisterClassW(&class);

        // The help window's class: the same, with its own procedure.
        let help_class_name = wide(HELP_CLASS_NAME);
        let help_class = WNDCLASSW {
            lpfnWndProc: Some(help_proc),
            lpszClassName: help_class_name.as_ptr(),
            ..class
        };
        RegisterClassW(&help_class);

        let owner_hwnd = if owner != 0 && IsWindow(owner as HWND) != 0 {
            owner as HWND
        } else {
            std::ptr::null_mut()
        };
        OWNER.store(owner_hwnd as isize, Ordering::Relaxed);

        // Work out the outer window size that gives the client area we want
        // (the title bar and borders are extra), then centre it on screen.
        let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU;
        let (client_w, client_h) = client_size();
        let mut rect = RECT { left: 0, top: 0, right: scale(client_w), bottom: scale(client_h) };
        AdjustWindowRectEx(&mut rect, style, 0, 0);
        let (w, h) = (rect.right - rect.left, rect.bottom - rect.top);
        let x = (GetSystemMetrics(SM_CXSCREEN) - w) / 2;
        let y = (GetSystemMetrics(SM_CYSCREEN) - h) / 2;

        let title = wide(&i18n::fill(word("settings_title", "{name} Settings"), &[("name", spec.title)]));
        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            title.as_ptr(),
            style,
            x, y, w, h,
            owner_hwnd,
            std::ptr::null_mut(),
            instance,
            std::ptr::null(),
        );
        if hwnd.is_null() {
            return;
        }
        if !owner_hwnd.is_null() {
            EnableWindow(owner_hwnd, 0);
        }
        DIALOG.store(hwnd as isize, Ordering::Relaxed);
        ShowWindow(hwnd, SW_SHOW);

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            // IsDialogMessageW gives a plain window dialog-style keyboard
            // handling: Tab between controls, Enter for OK, Esc for Cancel.
            // The help window, while open, gets the same for its messages.
            let help = HELP.load(Ordering::Relaxed) as HWND;
            if !help.is_null() && IsDialogMessageW(help, &msg) != 0 {
                continue;
            }
            if IsDialogMessageW(hwnd, &msg) == 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rtf_escapes_its_own_control_characters_and_unicode() {
        assert_eq!(rtf_escape(r"C:\ProgramData {x}"), r"C:\\ProgramData \{x\}");
        assert_eq!(rtf_escape("é"), "\\u233?");
    }

    #[test]
    fn a_help_page_becomes_formatted_rtf() {
        let page = "# Title\nIntro text.\n\n## Speed | 10% to 400%, default 100%\nBody.\n- Down: flying east.\n- No term here\n";
        let rtf = help_rtf(page);
        assert!(rtf.starts_with("{\\rtf1") && rtf.ends_with('}'));
        // It is sent as 8-bit text, so it must be pure ASCII.
        assert!(help_rtf("# Café {é}").is_ascii());
        // Title large and bold, heading bold with its detail smaller, the
        // bullet's term bold, and every element its own paragraph.
        assert!(rtf.contains("\\b\\fs32 Title\\b0"));
        assert!(rtf.contains("\\b\\fs24 Speed\\b0\\cf3\\fs18   10% to 400%, default 100%"));
        assert!(rtf.contains("\\bullet\\tab \\b Down:\\b0  flying east."));
        assert!(rtf.contains("\\bullet\\tab No term here"));
        // (Counting "\par\n", the paragraph end; "\par" alone also matches
        // the start of every "\pard".)
        assert_eq!(rtf.matches("\\par\n").count(), 6);
        // Braces balance, or the rich text box would show the code itself.
        let depth = rtf.chars().fold(0i32, |d, c| match c { '{' => d + 1, '}' => d - 1, _ => d });
        assert_eq!(depth, 0);
    }

    #[test]
    fn the_plain_fallback_keeps_every_word() {
        let page = "# Title\n## Speed | 10% to 400%\n- Down: east.\nText.";
        assert_eq!(help_plain(page), "TITLE\r\n\r\nSPEED   (10% to 400%)\r\n   *  Down: east.\r\nText.");
    }

    #[test]
    fn every_help_page_converts_cleanly_in_every_language() {
        for spec in ALL_SPECS {
            let Some(key) = spec.help else { continue };
            for &(code, _, _) in &i18n::LANGUAGES {
                let page = i18n::tr_in(code, key, "");
                assert!(!page.is_empty(), "{code}: no help page");
                let rtf = help_rtf(page);
                // Sent as 8-bit text: every other character is a code.
                assert!(rtf.is_ascii(), "{code}");
                let depth = rtf.chars().filter(|&c| c == '{').count() as i32 - rtf.chars().filter(|&c| c == '}').count() as i32;
                // Escaped braces in the text appear as "\{" and "\}" and
                // are counted too, in pairs only if the text balances; the
                // pages have none, so the structure must balance exactly.
                assert_eq!(depth, 0, "{} in {code}", spec.title);
            }
        }
        // Lunar Orbit's credits survive both forms.
        for &(code, _, _) in &i18n::LANGUAGES {
            let page = i18n::tr_in(code, crate::savers::lunar::HELP_KEY, "");
            assert!(help_rtf(page).contains("NASA / GSFC / Arizona State University"), "{code}");
            assert!(help_plain(page).contains("NASA / GSFC / LOLA Science Team"), "{code}");
        }
    }

    /// Every screensaver.
    const ALL_SPECS: [&crate::Spec; 6] = [
        &crate::savers::skyline::SPEC,
        &crate::savers::orions::SPEC,
        &crate::savers::storm::SPEC,
        &crate::savers::gotham::SPEC,
        &crate::savers::lunar::SPEC,
        &crate::savers::xmas::SPEC,
    ];

    /// The numbers in a piece of text, whatever its decimal mark.
    fn numbers(text: &str) -> Vec<f32> {
        let mut out = Vec::new();
        let mut current = String::new();
        for c in text.chars().chain([' ']) {
            if c.is_ascii_digit() || ((c == '.' || c == ',') && current.chars().last().is_some_and(|l| l.is_ascii_digit())) {
                current.push(if c == ',' { '.' } else { c });
            } else if !current.is_empty() {
                if let Ok(n) = current.trim_end_matches('.').parse() {
                    out.push(n);
                }
                current.clear();
            }
        }
        out
    }

    #[test]
    fn every_saver_has_a_help_page_that_matches_its_dialog_in_every_language() {
        use crate::settings::Kind;
        for spec in ALL_SPECS {
            let key = spec.help.unwrap_or_else(|| panic!("{} has no help page", spec.title));
            let id = spec.registry_key.rsplit('\\').next().unwrap();
            let english = i18n::tr_in("en", key, "");
            let english_details: Vec<&str> = english.lines().filter_map(|l| l.strip_prefix("## ")).filter_map(|h| h.split_once(" | ")).map(|(_, d)| d).collect();
            assert_eq!(english_details.len(), spec.defs.len(), "{}: a setting without help, or help without a setting", spec.title);
            // In English, each heading's range and default are the table's.
            for (def, detail) in spec.defs.iter().zip(&english_details) {
                assert_eq!(i18n::tr_in("en", &format!("{id}.label.{}", def.key), ""), def.label, "{}: the English label for {}", spec.title, def.key);
                match def.kind {
                    Kind::Slider => {
                        let word = def.zero_means.is_some();
                        let mut want = Vec::new();
                        if !(word && def.min == 0) {
                            want.push(def.min as f32);
                        }
                        want.push(def.max as f32);
                        if !(word && def.default == 0) {
                            want.push(def.default as f32);
                        }
                        assert_eq!(numbers(detail), want, "{}: the range given for {}", spec.title, def.key);
                    }
                    Kind::Toggle => {
                        let on = if def.default != 0 { "default on" } else { "default off" };
                        assert!(detail.ends_with(on), "{}: {} says {detail:?}", spec.title, def.key);
                    }
                    Kind::Custom(_) => {}
                }
            }
            let kinds = |page: &str| -> Vec<char> {
                page.lines().filter(|l| !l.trim().is_empty()).map(|l| if l.starts_with("## ") { 'h' } else if l.starts_with("# ") { 't' } else if l.starts_with("- ") { 'b' } else { 'p' }).collect()
            };
            for &(code, _, _) in &i18n::LANGUAGES {
                let page = i18n::tr_in(code, key, "");
                let headings: Vec<(&str, &str)> = page.lines().filter_map(|l| l.strip_prefix("## ")).filter_map(|h| h.split_once(" | ")).collect();
                assert_eq!(headings.len(), spec.defs.len(), "{} in {code}: a setting without a heading, or the other way round", spec.title);
                for (((name, detail), def), english_detail) in headings.iter().zip(spec.defs.iter()).zip(&english_details) {
                    // Named exactly as the dialog names it in that language,
                    // with the same numbers as English.
                    let label = i18n::tr_in(code, &format!("{id}.label.{}", def.key), def.label);
                    assert_eq!(*name, label, "{} in {code}: the heading for {} is not its label", spec.title, def.key);
                    assert_eq!(numbers(detail), numbers(english_detail), "{} in {code}: the range for {} differs from English", spec.title, def.key);
                }
                assert_eq!(kinds(page), kinds(english), "{} in {code}: the page's structure differs from English", spec.title);
            }
        }
    }
}
