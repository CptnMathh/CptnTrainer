// CptnTrainer - a standalone in-game trainer
// Copyright (C) 2025-2026 CptnMath
//
// License: GNU Affero General Public License v3 with additional terms
// (attribution is mandatory in any reuse, including AI-generated output).
// See the LICENSE file at the repository root. This notice must not be
// removed.

//! The launcher's front end: one window, three pages — Injection,
//! Downloads and Installation — picked from the sidebar, with the update
//! and the language at the top-right. Custom-drawn Win32 throughout: no
//! widgets, just panels, text and hit zones.

use super::*;
use crate::downloads::{self, Pack, Phase};
use crate::gfx::{self, Canvas, Fill, Image};
use crate::lang::{self, Lang, tr};
use crate::update;
use std::collections::HashMap;
use std::ptr::null_mut;
use windows_sys::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    BeginPaint, CreateSolidBrush, DEFAULT_CHARSET, DeleteObject, EndPaint, FillRect,
    GetStockObject, HDC, HGDIOBJ, InvalidateRect, NULL_PEN, PAINTSTRUCT, SelectObject,
    SetBkMode, SetTextColor, TRANSPARENT, TextOutW, UpdateWindow,
};
use windows_sys::Win32::Graphics::Gdi as gdi;
use windows_sys::Win32::System::Console::GetConsoleWindow;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

// TrackMouseEvent is not in the crate's enabled features — declared
// here, the struct word for word, so the hover can know when the
// cursor steps out of the window.
#[repr(C)]
struct TRACKMOUSEEVENT {
    cbSize: u32,
    dwFlags: u32,
    hwndTrack: HWND,
    dwHoverTime: u32,
}

// user32.lib is not in the default link set — asked for explicitly.
#[link(name = "user32")]
unsafe extern "system" {
    fn TrackMouseEvent(lpEventTrack: *mut TRACKMOUSEEVENT) -> i32;
    fn SetProcessDPIAware() -> i32;
}

// WM_MOUSELEAVE is missing from the crate's windows-sys version.
const WM_MOUSELEAVE: u32 = 0x02A3;

// ---------------------------------------------------------------------
// Layout — logical units, scaled by `app.scale` at paint time.
// ---------------------------------------------------------------------

const W: i32 = 980;
const H: i32 = 700;

// The sidebar: branding, the four pages, the downloads at work.
const SIDE_W: i32 = 236;
const NAV_X: i32 = 14;
const NAV_Y: i32 = 136;
const NAV_W: i32 = SIDE_W - NAV_X * 2;
const NAV_H: i32 = 54;
const NAV_STEP: i32 = NAV_H + 8;
const MINI_Y: i32 = 536;
const MINI_STEP: i32 = 54;

// The page: everything right of the sidebar, under the picture.
const X0: i32 = SIDE_W + 28;
const X1: i32 = W - 28;
const PAGE_W: i32 = X1 - X0;
const HERO_H: i32 = 154;
const TOP: i32 = 172;

// The header's three pills: Discord, update and language.
const PILL_Y: i32 = 18;
const PILL_H: i32 = 36;
const LANG_W: i32 = 96;
const LANG_X: i32 = X1 - LANG_W;
const UPD_W: i32 = 140;
const UPD_X: i32 = LANG_X - 10 - UPD_W;
const DISCORD_W: i32 = 120;
const DISCORD_X: i32 = UPD_X - 10 - DISCORD_W;
const DISCORD_PAGE: &str = "https://discord.gg/c2T9Mahzcb";
const DROP_W: i32 = 190;
const DROP_X: i32 = X1 - DROP_W;
const DROP_ROW: i32 = 36;
const DROP_PAD: i32 = 6;
const DROP_TOP: i32 = PILL_Y + PILL_H + 8;

// The Injection page.
const ROW_H: i32 = 46;
const ROWS_SHOWN: usize = 7;
const LIST_TOP: i32 = TOP + 8;
const LIST_BOTTOM: i32 = LIST_TOP + ROW_H * ROWS_SHOWN as i32;
const STATUS_Y: i32 = LIST_BOTTOM + 16;
const INJBTN_Y: i32 = 566;
const INJBTN_H: i32 = 66;

// The Downloads page: one card per pack.
const CARD_H: i32 = 202;
const CARD_STEP: i32 = CARD_H + 12;
const DLBTN_W: i32 = 206;
const DLBTN_H: i32 = 50;
const DLBTN_X: i32 = X1 - 22 - DLBTN_W;
const DLBTN_DY: i32 = 32;
// Under them, CptnMath's other program: a link to its page.
const SAVES_Y: i32 = TOP + CARD_STEP * 2 + 20;
const SAVES_H: i32 = 64;
const SAVES_BTN: (i32, i32, i32, i32) = (DLBTN_X, SAVES_Y + 11, DLBTN_W, 42);
const SAVES_PAGE: &str = "https://github.com/CptnMathh/SaveManager-VI/releases/tag/Release-v0.1.0";

// The page of the mods CptnMath likes: one card per mod, a link to its page.
const MOD_H: i32 = 162;
const MOD_STEP: i32 = MOD_H + 12;
const MOD_BTN_DY: i32 = 25;
// The cards scroll inside this band; four do not fit at once.
const MODS_TOP: i32 = TOP;
const MODS_BOTTOM: i32 = H - 18;

// The Installation page.
const HALF_W: i32 = (PAGE_W - 16) / 2;
const HOW_H: i32 = 244;
const NOTE_Y: i32 = TOP + HOW_H + 12;
const ISTATUS_Y: i32 = NOTE_Y + 52;
const ISTATUS_H: i32 = 104;
const IBTN_Y: i32 = ISTATUS_Y + ISTATUS_H + 14;
const IBTN_H: i32 = 54;
const INSTALL_X: i32 = X0;
const INSTALL_W: i32 = 260;
const UNINSTALL_X: i32 = X0 + INSTALL_W + 14;
const UNINSTALL_W: i32 = 220;

// Palette — a Vice City dusk: night violet, hot pink, sunset orange.
const BG: COLORREF = rgb(12, 9, 22);
const SIDE: COLORREF = rgb(17, 12, 31);
const PANEL: COLORREF = rgb(23, 17, 40);
const SKY_TOP: COLORREF = rgb(34, 14, 62);
const SKY_LOW: COLORREF = rgb(158, 38, 112);
const PANEL_EDGE: COLORREF = rgb(44, 34, 68);
const POPUP: COLORREF = rgb(30, 22, 50);
const BTN_IDLE: COLORREF = rgb(38, 29, 60);
const PINK: COLORREF = rgb(255, 56, 142);
const ORANGE: COLORREF = rgb(255, 146, 61);
const WHITE: COLORREF = rgb(246, 244, 252);
const SOFT: COLORREF = rgb(190, 176, 216);
const MUTED: COLORREF = rgb(152, 141, 182);
const YELLOW: COLORREF = rgb(255, 208, 66);
const BLURPLE: COLORREF = rgb(88, 101, 242);
const GREEN: COLORREF = rgb(72, 226, 178);
const RED: COLORREF = rgb(255, 98, 112);

const SEMI: i32 = 600;
const BOLD: i32 = 700;

const fn rgb(r: u32, g: u32, b: u32) -> COLORREF {
    r | (g << 8) | (b << 16)
}

enum Tone {
    Neutral,
    Ok,
    Err,
}

/// The four pages the sidebar switches between, in its order.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Inject = 0,
    Download = 1,
    Install = 2,
    Mods = 3,
}

const TABS: [Tab; 4] = [Tab::Inject, Tab::Download, Tab::Install, Tab::Mods];

/// Other authors' mods CptnMath likes, in the page's order.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mod {
    Florida = 0,
    Achievements = 1,
    ModStore = 2,
    ScamDuel = 3,
}

const MODS: [Mod; 4] = [Mod::Florida, Mod::Achievements, Mod::ModStore, Mod::ScamDuel];

impl Mod {
    fn name(self) -> &'static str {
        match self {
            Mod::ScamDuel => "ScamDuel",
            Mod::Achievements => "SumoNoir Achievements",
            Mod::Florida => "Real Florida Overhaul",
            Mod::ModStore => "ModStore6",
        }
    }

    fn page(self) -> &'static str {
        match self {
            Mod::ScamDuel => "https://github.com/dadsmallbuk1/ScamDuel/releases",
            Mod::Achievements => "https://github.com/Sumo1433/SumoNoir-Achievements/releases",
            Mod::Florida => "https://github.com/ZBGC/Real-Florida-Overhaul/releases",
            Mod::ModStore => "https://github.com/black-crow-dev/ModStore6/releases",
        }
    }

    fn about(self) -> &'static str {
        match self {
            Mod::ScamDuel => tr().scamduel_desc,
            Mod::Achievements => tr().achievements_desc,
            Mod::Florida => tr().florida_desc,
            Mod::ModStore => tr().modstore_desc,
        }
    }

    /// `owner/name` on GitHub, for the freshness check.
    fn repo(self) -> &'static str {
        self.page().trim_start_matches("https://github.com/").trim_end_matches("/releases")
    }
}

/// How long ago a mod published its latest GitHub release.
#[derive(Clone, Copy, PartialEq)]
enum Fresh {
    /// The check is still running.
    Pending,
    /// No release to show (none published, or GitHub unreachable): hide.
    Hidden,
    /// Days since the latest release.
    Age(i64),
}

/// A localized "two days ago" for `days` since the latest release.
fn ago_text(days: i64) -> String {
    let t = tr();
    if days <= 0 {
        t.ago_today.to_owned()
    } else if days == 1 {
        t.ago_yesterday.to_owned()
    } else if days < 7 {
        t.ago_days.replace("{}", &days.to_string())
    } else if days < 30 {
        t.ago_weeks.replace("{}", &(days / 7).to_string())
    } else if days < 365 {
        t.ago_months.replace("{}", &(days / 30).to_string())
    } else {
        t.ago_years.replace("{}", &(days / 365).to_string())
    }
}

/// What the cursor floats over — every interactive zone. Buttons and
/// the language control fade their highlight in and out; the list and
/// dropdown rows answer instantly.
#[derive(Clone, Copy, PartialEq)]
enum Hover {
    None,
    Lang,
    InjectBtn,
    InstallBtn,
    UninstallBtn,
    UpdateBtn,
    DiscordBtn,
    Row(usize),
    Drop(usize),
    Tab(Tab),
    Pack(Pack),
    SavesBtn,
    Mod(Mod),
}

/// The fading zones' indexes in `App::fades`.
const FADE_LANG: usize = 0;
const FADE_INJECT: usize = 1;
const FADE_INSTALL: usize = 2;
const FADE_UNINSTALL: usize = 3;
const FADE_UPDATE: usize = 4;
/// The first pack's; the second's follows.
const FADE_PACKS: usize = 5;
const FADE_SAVES: usize = 7;
const FADE_DISCORD: usize = 8;
/// The first mod's; the others' follow.
const FADE_MODS: usize = 9;

/// What the update's worker answers.
enum Updated {
    Checked(Result<update::Found, String>),
    Installed(Result<std::path::PathBuf, String>),
}

struct App {
    hwnd: HWND,
    scale: f32,
    tab: Tab,
    /// Whether the language dropdown is open over the page.
    lang_open: bool,
    /// The zone the cursor floats over.
    hover: Hover,
    /// The buttons' highlight fades, 0.0 off to 1.0 fully lit — the
    /// animation timer eases them toward the hover's targets.
    fades: [f32; 13],
    /// The update in flight, drained like the injection's.
    update_rx: Option<std::sync::mpsc::Receiver<Updated>>,
    /// The sidebar light's slide, from 0.0 on the first page to 3.0 on
    /// the last — eased like the fades.
    tab_pos: f32,
    /// The dropdown's cascade as it opens, 0.0 shut to 1.0 fully
    /// revealed — the rows drop in one after another.
    drop_anim: f32,
    /// The downloads' bars as drawn, easing toward the share done.
    bars: [f32; 2],
    /// What is installed of each pack, read when it may have changed.
    have: [usize; 2],
    /// Whether a download ran at the last look.
    downloading: bool,
    /// Another previews' pack is online.
    newer: bool,
    /// The part of the window that never changes, painted once.
    backdrop: gdi::HBITMAP,
    logo: Option<Image>,
    /// The listed programs' icons by pid, with the exe they came from.
    icons: HashMap<u32, (String, HICON)>,
    /// The last animation frame's time.
    frame: std::time::Instant,
    /// Whether TrackMouseEvent's leave watch is armed.
    tracking: bool,
    // The Injection page's state.
    /// Whether the list was read once: empty means something only then.
    listed: bool,
    /// The list being read, a thread's work: every program's modules are
    /// looked at.
    list_rx: Option<std::sync::mpsc::Receiver<Listing>>,
    shown: Vec<Proc>,
    ports: HashSet<u32>,
    selected: usize,
    scroll: usize,
    status: String,
    tone: Tone,
    busy: bool,
    /// The exe the injection succeeded into — the Inject button greys
    /// out for good: the trainer is in, nothing left to do here.
    injected: Option<String>,
    /// The running injection's result, drained on the next timer tick.
    rx: Option<std::sync::mpsc::Receiver<(String, Result<(), String>)>>,
    /// While set and fresh, `refresh` leaves the status line alone —
    /// an injection's outcome is not wiped by the 5 s auto-refresh.
    status_hold: Option<std::time::Instant>,
    /// The last injection was refused for lack of rights: offer the restart.
    ask_elevation: bool,
    // The Installation page's state.
    dir: Option<std::path::PathBuf>,
    carriers: Vec<String>,
    /// The installed trainer is not the one this injector carries.
    outdated: bool,
    install_status: String,
    install_tone: Tone,
    /// The running install/uninstall's outcome, drained like the
    /// injection's — the copies and the exe scan never block the UI.
    install_rx: Option<std::sync::mpsc::Receiver<Result<String, String>>>,
    /// The install scan's answer (its folder, whether the trainer there is
    /// outdated, the exes that would load it): hundreds of megabytes read
    /// and hashed — a thread's work, never the window's.
    scan_rx: Option<std::sync::mpsc::Receiver<(std::path::PathBuf, bool, Vec<String>)>>,
    /// The files moved while a scan ran: its answer is dropped for a new one.
    scan_again: bool,
    // The favorites page's state.
    /// The cards' scroll, in logical pixels.
    mods_scroll: i32,
    /// Each mod's freshness, in the page's order.
    mod_fresh: [Fresh; MODS.len()],
    /// The freshness checks in flight, read off the window's thread.
    mod_rx: Option<std::sync::mpsc::Receiver<(usize, Fresh)>>,
}

/// The programs to list, read off the window's thread.
struct Listing {
    shown: Vec<Proc>,
    ports: HashSet<u32>,
    /// The icons of the programs that had none yet. `HICON`s as numbers:
    /// they are the process's, a thread may hand them to another.
    icons: Vec<(u32, String, isize)>,
}

pub fn run() {
    unsafe {
        // The executable still has a console entry point for `logs` and
        // scripted injection, but a normal launch presents only this window.
        let console = GetConsoleWindow();
        if !console.is_null() {
            ShowWindow(console, SW_HIDE);
        }
        update::cleanup();
        downloads::cleanup();
        // Drawn at the screen's own pixels: Windows would blur the texts by
        // stretching the window on a scaled screen.
        SetProcessDPIAware();
        let instance = GetModuleHandleW(null_mut());
        let class = wide("CptnTrainerInjectorWindow");
        let title = wide("CptnTrainer");
        let scale = screen_scale();
        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(window_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: instance,
            // Icon 1, embedded by build.rs: Explorer and the window share it.
            // The stock application icon stands in if the resource is missing.
            hIcon: {
                let icon = LoadIconW(instance, 1usize as *const u16);
                if icon.is_null() {
                    LoadIconW(null_mut(), IDI_APPLICATION)
                } else {
                    icon
                }
            },
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hbrBackground: null_mut(),
            lpszMenuName: null_mut(),
            lpszClassName: class.as_ptr(),
        };
        if RegisterClassW(&wc) == 0 {
            return;
        }
        let state = Box::new(App {
            hwnd: null_mut(),
            scale,
            tab: Tab::Inject,
            lang_open: false,
            hover: Hover::None,
            fades: [0.0; 13],
            update_rx: None,
            tab_pos: 0.0,
            drop_anim: 0.0,
            bars: [0.0; 2],
            have: downloads::PACKS.map(downloads::installed),
            downloading: false,
            newer: false,
            backdrop: null_mut(),
            logo: gfx::start().then(|| Image::read(include_bytes!("Icon.png"))).flatten(),
            icons: HashMap::new(),
            frame: std::time::Instant::now(),
            tracking: false,
            listed: false,
            list_rx: None,
            shown: Vec::new(),
            ports: HashSet::new(),
            selected: 0,
            scroll: 0,
            status: String::new(),
            tone: Tone::Neutral,
            busy: false,
            injected: None,
            rx: None,
            status_hold: None,
            ask_elevation: false,
            dir: None,
            carriers: Vec::new(),
            outdated: false,
            install_status: String::new(),
            install_tone: Tone::Neutral,
            install_rx: None,
            scan_rx: None,
            scan_again: false,
            mods_scroll: 0,
            mod_fresh: [Fresh::Pending; MODS.len()],
            mod_rx: None,
        });
        // Ownership moves into the window: WM_DESTROY reclaims the box
        // through GWLP_USERDATA — anything else drops nothing.
        let raw = Box::into_raw(state);
        // The size asked for is the CLIENT's — CreateWindowExW takes the
        // outer frame, so the borders and title bar are added back with
        // AdjustWindowRect or the page's bottom rows end up clipped.
        let style = WS_OVERLAPPEDWINDOW & !(WS_MAXIMIZEBOX | WS_THICKFRAME);
        let mut frame = RECT {
            left: 0,
            top: 0,
            right: (W as f32 * scale).round() as i32,
            bottom: (H as f32 * scale).round() as i32,
        };
        AdjustWindowRect(&mut frame, style, 0);
        let hwnd = CreateWindowExW(
            0,
            class.as_ptr(),
            title.as_ptr(),
            style,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            frame.right - frame.left,
            frame.bottom - frame.top,
            null_mut(),
            null_mut(),
            instance,
            raw.cast(),
        );
        if hwnd.is_null() {
            drop(Box::from_raw(raw));
            return;
        }
        let state = &mut *raw;
        state.hwnd = hwnd;
        refresh(state);
        reload_install(state);
        start_freshness(state);
        SetTimer(hwnd, 1, 5_000, None);
        // The injection's answer lands fast — polling it on the 5 s
        // refresh timer made a quick inject look like it took seconds.
        SetTimer(hwnd, 3, 100, None);
        // The animation tick: hovers fade, the underline slides, the
        // dropdown cascades — it repaints only while something moves.
        SetTimer(hwnd, 4, 16, None);
        ShowWindow(hwnd, SW_SHOW);
        UpdateWindow(hwnd);
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

/// Picks up a finished injection's answer, if one is waiting: the UI
/// never blocks on the remote thread's wait. Answers whether the
/// status changed (a redraw is due).
fn drain_result(app: &mut App) -> bool {
    let Some(rx) = &app.rx else { return false };
    let Ok((exe, result)) = rx.try_recv() else { return false };
    app.rx = None;
    app.busy = false;
    app.status_hold = Some(std::time::Instant::now());
    match result {
        Ok(()) => {
            app.status = tr().injected_into_fmt.replace("{c}", &exe);
            app.tone = Tone::Ok;
            app.injected = Some(exe);
            log_line("injector: CptnTrainer.dll injected");
        }
        Err(e) => {
            app.status = tr()
                .inject_failed_fmt
                .replace("{c}", &exe)
                .replace("{e}", &e);
            app.tone = Tone::Err;
            log_line(&format!("injector: injection failed: {e}"));
            if e.contains(ADMIN_HINT) {
                app.ask_elevation = true;
            }
        }
    }
    true
}

/// Offers the restart as Administrator. The box pumps messages, which
/// re-enter the window procedure: no `&mut App` may be alive here.
unsafe fn offer_elevation(hwnd: HWND) {
    let answer = MessageBoxW(
        hwnd,
        wide(tr().elevate_ask).as_ptr(),
        wide("CptnTrainer").as_ptr(),
        box_style(MB_YESNO | MB_ICONWARNING),
    );
    if answer == IDYES {
        match crate::relaunch_as_admin() {
            Ok(()) => std::process::exit(0),
            Err(e) => log_line(&format!("injector: relaunch as admin failed: {e}")),
        }
    }
}

/// Arabic boxes read and line up from the right.
fn box_style(flags: u32) -> u32 {
    if matches!(lang::current(), Lang::Ar) { flags | MB_RTLREADING | MB_RIGHT } else { flags }
}

/// A message box over the window; `true` on Yes (or OK).
unsafe fn ask_box(hwnd: HWND, text: &str, yes_no: bool) -> bool {
    let flags = if yes_no { MB_YESNO | MB_ICONQUESTION } else { MB_OK | MB_ICONINFORMATION };
    let answer = MessageBoxW(hwnd, wide(text).as_ptr(), wide("CptnTrainer - Update").as_ptr(), box_style(flags));
    answer == IDYES || answer == IDOK
}

/// Picks up the update worker's answer. The channel is taken out before
/// any box opens: the boxes pump this window's messages.
unsafe fn drain_update(hwnd: HWND) {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut App;
    if ptr.is_null() {
        return;
    }
    let message = {
        let app = &mut *ptr;
        let Some(rx) = &app.update_rx else { return };
        match rx.try_recv() {
            Ok(message) => message,
            Err(_) => return,
        }
    };
    // `update_rx` stays set while a box is up, so a second click waits.
    let fr = matches!(lang::current(), Lang::Fr);
    let turkish = matches!(lang::current(), Lang::Tr);
    let t = |french: &str, english: &str| {
        if let Some(line) = update_line(lang::current(), english) {
            line.to_owned()
        } else if turkish {
            // Turkish for the update boxes; any other text falls back to English.
            match english {
                "You already have the latest version." => "Zaten en son sürümü kullanıyorsun.",
                "New version:" => "Yeni sürüm:",
                "Download it and restart the injector?" => "İndirip injector'ı yeniden başlatalım mı?",
                "No verifiable file in the release. Open its page?" => {
                    "Sürümde doğrulanabilir dosya yok. Sayfası açılsın mı?"
                }
                "Updated, the injector restarts.\nIf you use Installation, press INSTALL again." => {
                    "Güncellendi, injector yeniden başlıyor.\nKurulum kullanıyorsan KUR'a yeniden bas."
                }
                "Update failed:" => "Güncelleme başarısız:",
                "Open the releases page?" => "Sürümler sayfası açılsın mı?",
                _ => english,
            }
            .to_owned()
        } else if fr {
            french.to_owned()
        } else {
            english.to_owned()
        }
    };
    let open_page = || browse(update::PAGE);
    let mut next = None;
    match message {
        Updated::Checked(Ok(update::Found::UpToDate)) => {
            ask_box(hwnd, &t("Tu as déjà la dernière version.", "You already have the latest version."), false);
        }
        Updated::Checked(Ok(update::Found::Ready(release))) => {
            let question = format!(
                "{} {}\n{}",
                t("Nouvelle version :", "New version:"),
                release.tag,
                t("La télécharger et redémarrer l'injecteur ?", "Download it and restart the injector?"),
            );
            if ask_box(hwnd, &question, true) {
                let (tx, rx) = std::sync::mpsc::channel();
                next = Some(rx);
                std::thread::spawn(move || {
                    let _ = tx.send(Updated::Installed(update::install(&release)));
                });
            }
        }
        Updated::Checked(Ok(update::Found::Manual(tag))) => {
            let question = format!(
                "{} {tag}\n{}",
                t("Nouvelle version :", "New version:"),
                t("Pas de fichier vérifiable dans la release. Ouvrir la page ?", "No verifiable file in the release. Open its page?"),
            );
            if ask_box(hwnd, &question, true) {
                open_page();
            }
        }
        Updated::Installed(Ok(exe)) => {
            ask_box(
                hwnd,
                &t(
                    "Mise à jour installée, l'injecteur redémarre.\nSi tu utilises Installation, refais INSTALL.",
                    "Updated, the injector restarts.\nIf you use Installation, press INSTALL again.",
                ),
                false,
            );
            if std::process::Command::new(exe).spawn().is_ok() {
                std::process::exit(0);
            }
        }
        Updated::Checked(Err(e)) | Updated::Installed(Err(e)) => {
            let question = format!(
                "{} {e}\n{}",
                t("Mise à jour impossible :", "Update failed:"),
                t("Ouvrir la page des releases ?", "Open the releases page?"),
            );
            if ask_box(hwnd, &question, true) {
                open_page();
            }
        }
    }
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut App;
    if !ptr.is_null() {
        (*ptr).update_rx = next;
        InvalidateRect(hwnd, null_mut(), 0);
    }
}

/// The Installation page's view of the world: where the dll was put,
/// which exes there would load it, and the shape of the status panel.
fn reload_install(app: &mut App) {
    app.dir = installed_dir();
    // The scan reads the dlls and the big exes whole: a worker's job, picked
    // up by the fast timer, one at a time. The page shows the last answer
    // until then.
    if let Some(dir) = app.dir.as_ref().filter(|dir| installed_in(dir)) {
        if app.scan_rx.is_none() {
            let dir = dir.clone();
            let (tx, rx) = std::sync::mpsc::channel();
            app.scan_rx = Some(rx);
            std::thread::spawn(move || {
                let outdated = install_outdated(&dir);
                let found = mods_carrying_exes(&dir);
                let _ = tx.send((dir, outdated, found));
            });
        }
    } else {
        app.outdated = false;
        app.carriers = Vec::new();
        app.scan_rx = None;
        app.scan_again = false;
    }
}

/// Picks up the install/uninstall and carrier-scan answers, if any are
/// waiting. Answers whether a redraw is due.
fn drain_install(app: &mut App) -> bool {
    let (mut changed, mut installed) = (false, false);
    if let Some(rx) = &app.install_rx {
        if let Ok(result) = rx.try_recv() {
            app.install_rx = None;
            installed = true;
            match result {
                Ok(msg) => {
                    app.install_status = msg;
                    app.install_tone = Tone::Ok;
                }
                Err(e) => {
                    app.install_status = e;
                    app.install_tone = Tone::Err;
                }
            }
            changed = true;
        }
    }
    if let Some(rx) = &app.scan_rx {
        if let Ok((dir, outdated, found)) = rx.try_recv() {
            app.scan_rx = None;
            if std::mem::take(&mut app.scan_again) {
                reload_install(app);
            } else if app.dir.as_ref() == Some(&dir) {
                app.outdated = outdated;
                app.carriers = found;
                changed = true;
            }
        }
    }
    if installed {
        // The files moved: scanned again, and only then. A scan's own answer
        // asking for the next one would never end.
        app.scan_again = app.scan_rx.is_some();
        reload_install(app);
    }
    changed
}

/// Follows the downloads: a redraw while one runs, and once more when it
/// ends, with what is installed read again.
fn watch_downloads(app: &mut App) -> bool {
    let running = downloads::any_running();
    let was = std::mem::replace(&mut app.downloading, running);
    if was {
        // One pack may end while the other goes on.
        for pack in downloads::PACKS {
            if !downloads::view(pack).running() {
                app.have[pack as usize] = downloads::installed(pack);
            }
        }
    }
    downloads::look();
    let newer = downloads::newer(Pack::Previews);
    running | was | (std::mem::replace(&mut app.newer, newer) != newer)
}

/// Opens a page in the player's browser.
fn browse(url: &str) {
    let _ = std::process::Command::new("explorer.exe").arg(url).spawn();
}

/// Whether a logical point is on the SaveManager's button.
fn on_saves(x: i32, y: i32) -> bool {
    let (bx, by, bw, bh) = SAVES_BTN;
    inside(x, y, bx, by, bw, bh)
}

/// A point's membership in a logical rectangle.
fn inside(x: i32, y: i32, rx: i32, ry: i32, rw: i32, rh: i32) -> bool {
    (rx..rx + rw).contains(&x) && (ry..ry + rh).contains(&y)
}

/// Whether a logical point is inside the open language dropdown.
fn in_dropdown(x: i32, y: i32) -> bool {
    inside(x, y, DROP_X, DROP_TOP, DROP_W, DROP_ROW * lang::COUNT as i32 + DROP_PAD * 2)
}

/// The dropdown row under a logical y.
fn dropdown_row(y: i32) -> usize {
    ((y - DROP_TOP - DROP_PAD) / DROP_ROW).clamp(0, lang::COUNT as i32 - 1) as usize
}

/// The pack whose button is under a logical point of the Downloads page.
fn pack_at(x: i32, y: i32) -> Option<Pack> {
    downloads::PACKS
        .into_iter()
        .find(|&p| inside(x, y, DLBTN_X, TOP + CARD_STEP * p as i32 + DLBTN_DY, DLBTN_W, DLBTN_H))
}

/// The mod whose button is under a logical point of the mods' page.
fn mod_at(app: &App, x: i32, y: i32) -> Option<Mod> {
    mod_hit(app.mods_scroll, x, y)
}

/// The mod whose button is under a point, with the page scrolled by `scroll`.
fn mod_hit(scroll: i32, x: i32, y: i32) -> Option<Mod> {
    if !(MODS_TOP..MODS_BOTTOM).contains(&y) {
        return None;
    }
    MODS.into_iter()
        .find(|&m| inside(x, y, DLBTN_X, TOP + MOD_STEP * m as i32 + MOD_BTN_DY - scroll, DLBTN_W, DLBTN_H))
}

/// How far the cards can scroll: the overflow past the band, 0 when they fit.
const fn mods_max_scroll() -> i32 {
    let over = TOP + MOD_STEP * (MODS.len() as i32 - 1) + MOD_H - MODS_BOTTOM;
    if over > 0 { over } else { 0 }
}

/// Starts the per-mod freshness checks, one request each, in the background.
fn start_freshness(app: &mut App) {
    let (tx, rx) = std::sync::mpsc::channel();
    app.mod_rx = Some(rx);
    std::thread::spawn(move || {
        for m in MODS {
            let fresh = match update::release_age_days(m.repo()) {
                Some(days) => Fresh::Age(days),
                None => Fresh::Hidden,
            };
            let _ = tx.send((m as usize, fresh));
        }
    });
}

/// Takes the freshness answers that have arrived. Answers whether a redraw
/// is due.
fn drain_fresh(app: &mut App) -> bool {
    let mut changed = false;
    if let Some(rx) = &app.mod_rx {
        while let Ok((i, fresh)) = rx.try_recv() {
            if let Some(slot) = app.mod_fresh.get_mut(i) {
                *slot = fresh;
                changed = true;
            }
        }
    }
    changed
}

/// The page whose name is under a logical point of the sidebar.
fn tab_at(x: i32, y: i32) -> Option<Tab> {
    TABS.into_iter().find(|&t| inside(x, y, NAV_X, NAV_Y + NAV_STEP * t as i32, NAV_W, NAV_H))
}

/// The process row under a logical point of the Injection page.
fn row_at(app: &App, x: i32, y: i32) -> Option<usize> {
    if !inside(x, y, X0, LIST_TOP, PAGE_W, LIST_BOTTOM - LIST_TOP) {
        return None;
    }
    let i = app.scroll + ((y - LIST_TOP) / ROW_H) as usize;
    (i < app.shown.len()).then_some(i)
}

/// The interactive zone under a logical point — the hit-test both the
/// hover and the click share, so what lights up is always what fires.
fn zone_at(app: &App, x: i32, y: i32) -> Hover {
    // The open dropdown covers the page — its rows answer first.
    if app.lang_open {
        return if in_dropdown(x, y) {
            Hover::Drop(dropdown_row(y))
        } else {
            Hover::None
        };
    }
    if inside(x, y, LANG_X, PILL_Y, LANG_W, PILL_H) {
        return Hover::Lang;
    }
    if let Some(tab) = tab_at(x, y) {
        return Hover::Tab(tab);
    }
    if inside(x, y, UPD_X, PILL_Y, UPD_W, PILL_H) {
        return Hover::UpdateBtn;
    }
    if inside(x, y, DISCORD_X, PILL_Y, DISCORD_W, PILL_H) {
        return Hover::DiscordBtn;
    }
    match app.tab {
        Tab::Inject => {
            if inside(x, y, X0, INJBTN_Y, PAGE_W, INJBTN_H) {
                Hover::InjectBtn
            } else {
                row_at(app, x, y).map_or(Hover::None, Hover::Row)
            }
        }
        Tab::Download if on_saves(x, y) => Hover::SavesBtn,
        Tab::Download => pack_at(x, y).map_or(Hover::None, Hover::Pack),
        Tab::Install => {
            if inside(x, y, INSTALL_X, IBTN_Y, INSTALL_W, IBTN_H) {
                Hover::InstallBtn
            } else if inside(x, y, UNINSTALL_X, IBTN_Y, UNINSTALL_W, IBTN_H) {
                Hover::UninstallBtn
            } else {
                Hover::None
            }
        }
        Tab::Mods => mod_at(app, x, y).map_or(Hover::None, Hover::Mod),
    }
}

/// One animation frame: eases every moving value toward its target —
/// the buttons' fades chase the hover, the light slides to its page,
/// the bars grow, the dropdown cascades open. Answers whether anything still
/// moves (and so whether a repaint is due). The step follows the time
/// passed, not the frames: a slow screen is not a slow window.
fn animate(app: &mut App) -> bool {
    let now = std::time::Instant::now();
    let passed = now.duration_since(std::mem::replace(&mut app.frame, now)).as_secs_f32();
    let step = ease_step(passed);
    let mut moving = false;
    let mut ease = |value: &mut f32, target: f32| {
        if *value != target {
            *value += (target - *value) * step;
            if (*value - target).abs() < 0.005 {
                *value = target;
            }
            moving = true;
        }
    };
    let lit = |zone: Hover| if app.hover == zone { 1.0 } else { 0.0 };
    ease(&mut app.fades[FADE_LANG], lit(Hover::Lang));
    ease(&mut app.fades[FADE_INJECT], lit(Hover::InjectBtn));
    ease(&mut app.fades[FADE_INSTALL], lit(Hover::InstallBtn));
    ease(&mut app.fades[FADE_UNINSTALL], lit(Hover::UninstallBtn));
    ease(&mut app.fades[FADE_UPDATE], lit(Hover::UpdateBtn));
    ease(&mut app.fades[FADE_DISCORD], lit(Hover::DiscordBtn));
    ease(&mut app.fades[FADE_SAVES], lit(Hover::SavesBtn));
    for m in MODS {
        ease(&mut app.fades[FADE_MODS + m as usize], lit(Hover::Mod(m)));
    }
    for pack in downloads::PACKS {
        ease(&mut app.fades[FADE_PACKS + pack as usize], lit(Hover::Pack(pack)));
        let view = downloads::view(pack);
        let share = if view.running() { view.share().unwrap_or(0.0) } else { 0.0 };
        let bar = &mut app.bars[pack as usize];
        // A new bar starts empty, it does not run backwards.
        if share < *bar {
            *bar = share;
        }
        ease(bar, share);
    }
    ease(&mut app.tab_pos, app.tab as i32 as f32);
    ease(&mut app.drop_anim, if app.lang_open { 1.0 } else { 0.0 });
    moving
}

/// The share of the way left that a moving value does in `passed` seconds:
/// nearly there after a tenth of a second.
fn ease_step(passed: f32) -> f32 {
    1.0 - (-passed.min(0.1) / 0.035).exp()
}

/// A color lerped toward another — the fades' lightening pass.
fn blend(a: COLORREF, b: COLORREF, t: f32) -> COLORREF {
    let ch = |shift: u32| {
        let ca = ((a >> shift) & 0xFF) as f32;
        let cb = ((b >> shift) & 0xFF) as f32;
        (ca + (cb - ca) * t) as u32
    };
    ch(0) | (ch(8) << 8) | (ch(16) << 16)
}

unsafe extern "system" fn window_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg == WM_NCCREATE {
        let cs = &*(lp as *const CREATESTRUCTW);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, cs.lpCreateParams as isize);
    }
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut App;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wp, lp);
    }
    let app = &mut *ptr;
    match msg {
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            draw(hwnd, app);
            0
        }
        WM_TIMER if wp == 3 => {
            // The fast poll: the workers' answers, nothing else.
            drain_update(hwnd);
            // The update's boxes pump messages: the state is taken again.
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut App;
            if ptr.is_null() {
                return 0;
            }
            let app = &mut *ptr;
            let got = drain_result(app) | drain_list(app) | drain_install(app) | watch_downloads(app) | drain_fresh(app);
            let ask = std::mem::take(&mut app.ask_elevation);
            if got {
                InvalidateRect(hwnd, null_mut(), 0);
            }
            if ask {
                offer_elevation(hwnd);
            }
            0
        }
        WM_TIMER if wp == 4 => {
            if animate(app) {
                InvalidateRect(hwnd, null_mut(), 0);
                // Painted at once: a paint waits behind everything else.
                UpdateWindow(hwnd);
            }
            0
        }
        WM_TIMER => {
            refresh(app);
            0
        }
        WM_LBUTTONDOWN => {
            let x = ((lp as i16) as f32 / app.scale) as i32;
            let y = (((lp >> 16) as i16) as f32 / app.scale) as i32;
            click(hwnd, app, x, y);
            InvalidateRect(hwnd, null_mut(), 0);
            0
        }
        WM_MOUSEMOVE => {
            let x = ((lp as i16) as f32 / app.scale) as i32;
            let y = (((lp >> 16) as i16) as f32 / app.scale) as i32;
            let zone = zone_at(app, x, y);
            if zone != app.hover {
                app.hover = zone;
                InvalidateRect(hwnd, null_mut(), 0);
            }
            // The hand over anything clickable — the launcher feels it.
            SetCursor(if zone == Hover::None {
                LoadCursorW(null_mut(), IDC_ARROW)
            } else {
                LoadCursorW(null_mut(), IDC_HAND)
            });
            // Asked once per entry: Windows posts WM_MOUSELEAVE when the
            // cursor steps out, so the highlight never sticks.
            if !app.tracking {
                let mut tme: TRACKMOUSEEVENT = std::mem::zeroed();
                tme.cbSize = std::mem::size_of::<TRACKMOUSEEVENT>() as u32;
                tme.dwFlags = 0x2; // TME_LEAVE
                tme.hwndTrack = hwnd;
                TrackMouseEvent(&mut tme);
                app.tracking = true;
            }
            0
        }
        WM_MOUSELEAVE => {
            app.tracking = false;
            if app.hover != Hover::None {
                app.hover = Hover::None;
                InvalidateRect(hwnd, null_mut(), 0);
                SetCursor(LoadCursorW(null_mut(), IDC_ARROW));
            }
            0
        }
        WM_MOUSEWHEEL => {
            if app.tab == Tab::Inject {
                let delta = ((wp >> 16) as i16) as i32;
                if delta < 0 {
                    app.selected = (app.selected + 1).min(app.shown.len().saturating_sub(1));
                } else {
                    app.selected = app.selected.saturating_sub(1);
                }
                keep_visible(app);
            } else if app.tab == Tab::Mods {
                let delta = ((wp >> 16) as i16) as i32;
                app.mods_scroll = (app.mods_scroll - delta / 2).clamp(0, mods_max_scroll());
            }
            InvalidateRect(hwnd, null_mut(), 0);
            0
        }
        WM_KEYDOWN => {
            match wp as u32 {
                // Escape closes the language dropdown first.
                0x1B if app.lang_open => app.lang_open = false,
                0x26 if app.tab == Tab::Inject => {
                    app.selected = app.selected.saturating_sub(1);
                    keep_visible(app);
                }
                0x28 if app.tab == Tab::Inject => {
                    app.selected = (app.selected + 1).min(app.shown.len().saturating_sub(1));
                    keep_visible(app);
                }
                0x0D if app.tab == Tab::Inject => inject_selected(app),
                _ => return DefWindowProcW(hwnd, msg, wp, lp),
            }
            InvalidateRect(hwnd, null_mut(), 0);
            0
        }
        WM_DESTROY => {
            downloads::stop_all();
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            drop(Box::from_raw(ptr));
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

/// One left click, routed through the window's hit zones in their
/// stacking order: the open dropdown first, then the header, the sidebar,
/// and the active page's own controls.
fn click(hwnd: HWND, app: &mut App, x: i32, y: i32) {
    // The open dropdown swallows the click wherever it lands.
    if app.lang_open {
        if in_dropdown(x, y) {
            lang::set_index(dropdown_row(y));
        }
        app.lang_open = false;
        return;
    }
    // The language button.
    if inside(x, y, LANG_X, PILL_Y, LANG_W, PILL_H) {
        app.lang_open = true;
        return;
    }
    if inside(x, y, DISCORD_X, PILL_Y, DISCORD_W, PILL_H) {
        browse(DISCORD_PAGE);
        return;
    }
    if inside(x, y, UPD_X, PILL_Y, UPD_W, PILL_H) {
        // Not during an injection or an install, the files are in use, nor
        // during a download, which the restart would lose.
        if app.update_rx.is_none() && !app.busy && app.install_rx.is_none() && !downloads::any_running() {
            let (tx, rx) = std::sync::mpsc::channel();
            app.update_rx = Some(rx);
            std::thread::spawn(move || {
                let _ = tx.send(Updated::Checked(update::check()));
            });
        }
        return;
    }
    if let Some(tab) = tab_at(x, y) {
        app.tab = tab;
        match tab {
            Tab::Inject | Tab::Mods => {}
            Tab::Download => app.have = downloads::PACKS.map(downloads::installed),
            Tab::Install => reload_install(app),
        }
        return;
    }
    match app.tab {
        Tab::Inject => click_inject(app, x, y),
        Tab::Download => {
            // The same button starts a download and stops it.
            if let Some(pack) = pack_at(x, y) {
                if downloads::view(pack).running() {
                    downloads::cancel(pack);
                } else {
                    // The restart of an update under way would lose it.
                    if app.update_rx.is_none() {
                        downloads::start(pack);
                    }
                }
            } else if on_saves(x, y) {
                browse(SAVES_PAGE);
            }
        }
        Tab::Install => click_install(hwnd, app, x, y),
        Tab::Mods => {
            if let Some(m) = mod_at(app, x, y) {
                browse(m.page());
            }
        }
    }
}

/// The Injection page's hit zones: the process rows and the big button.
fn click_inject(app: &mut App, x: i32, y: i32) {
    if let Some(i) = row_at(app, x, y) {
        app.selected = i;
    } else if inside(x, y, X0, INJBTN_Y, PAGE_W, INJBTN_H) {
        inject_selected(app);
    }
}

/// The Installation page's hit zones: Install and Uninstall.
fn click_install(hwnd: HWND, app: &mut App, x: i32, y: i32) {
    if !(IBTN_Y..IBTN_Y + IBTN_H).contains(&y) {
        return;
    }
    if (INSTALL_X..INSTALL_X + INSTALL_W).contains(&x) {
        // One install pass at a time: the buttons go quiet while the
        // worker copies and scans — the window stays alive meanwhile.
        if app.install_rx.is_some() {
            return;
        }
        // Over an existing install (its folder is known) the button just
        // updates it in place; the picker only comes for a first install.
        let known = app
            .dir
            .clone()
            .filter(|dir| installed_in(dir));
        let target = match known {
            Some(dir) => Some(dir),
            None => pick_folder(hwnd),
        };
        match target {
            // A cancelled picker says nothing — the user cancelled on purpose.
            None => return,
            Some(dir) => {
                log_line(&format!("install: folder: {}", dir.display()));
                let (tx, rx) = std::sync::mpsc::channel();
                app.install_rx = Some(rx);
                std::thread::spawn(move || {
                    let _ = tx.send(install_in(&dir));
                });
            }
        }
    } else if (UNINSTALL_X..UNINSTALL_X + UNINSTALL_W).contains(&x) {
        if app.install_rx.is_some() {
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        app.install_rx = Some(rx);
        std::thread::spawn(move || {
            let _ = tx.send(uninstall());
        });
    } else {
        return;
    }
    reload_install(app);
}

/// Asks for a fresh list; `drain_list` shows it once read.
fn refresh(app: &mut App) {
    if app.list_rx.is_some() {
        return;
    }
    let known: HashMap<u32, String> = app.icons.iter().map(|(pid, (exe, _))| (*pid, exe.clone())).collect();
    let (tx, rx) = std::sync::mpsc::channel();
    app.list_rx = Some(rx);
    std::thread::spawn(move || {
        let _ = tx.send(list_programs(&known));
    });
}

/// The programs worth listing: the favorites, what looks like a port, then
/// the others with a window. `known` are those whose icon was read.
fn list_programs(known: &HashMap<u32, String>) -> Listing {
    let own = std::process::id();
    let all: Vec<Proc> = processes().into_iter().filter(|p| p.pid != own).collect();
    let apps = app_pids();
    let mut ids = Vec::new();
    for fav in FAVORITES {
        if let Some(p) = all
            .iter()
            .find(|p| p.exe.eq_ignore_ascii_case(fav) && !excluded(&p.exe))
        {
            ids.push(p.pid);
        }
    }
    let mut ports = HashSet::new();
    for p in &all {
        if excluded(&p.exe) {
            continue;
        }
        if has_title_image(p.pid) || is_game_exe(&p.exe) {
            ports.insert(p.pid);
            if !ids.contains(&p.pid) {
                ids.push(p.pid);
            }
        }
    }
    for p in &all {
        if apps.contains(&p.pid) && !ids.contains(&p.pid) && !excluded(&p.exe) {
            ids.push(p.pid);
        }
    }
    let shown: Vec<Proc> = ids
        .iter()
        .filter_map(|id| all.iter().find(|p| p.pid == *id))
        .map(|p| Proc {
            pid: p.pid,
            exe: p.exe.clone(),
        })
        .collect();
    let icons = shown
        .iter()
        .filter(|p| known.get(&p.pid) != Some(&p.exe))
        .map(|p| (p.pid, p.exe.clone(), unsafe { exe_icon(p.pid) } as isize))
        .collect();
    Listing { shown, ports, icons }
}

/// Shows the list that was asked for, if it is there. Answers whether
/// anything on the page changed.
fn drain_list(app: &mut App) -> bool {
    let Some(Ok(list)) = app.list_rx.as_ref().map(|rx| rx.try_recv()) else { return false };
    app.list_rx = None;
    let ids = |shown: &[Proc]| shown.iter().map(|p| (p.pid, p.exe.clone())).collect::<Vec<_>>();
    let changed = !app.listed || ids(&app.shown) != ids(&list.shown) || app.ports != list.ports;
    let old_status = app.status.clone();
    let selected_pid = app.shown.get(app.selected).map(|p| p.pid);
    let old_scroll = app.scroll;
    app.listed = true;
    app.shown = list.shown;
    app.ports = list.ports;
    refresh_icons(app, list.icons);
    app.selected = selected_pid
        .and_then(|pid| app.shown.iter().position(|p| p.pid == pid))
        .unwrap_or_else(|| app.selected.min(app.shown.len().saturating_sub(1)));
    app.scroll = old_scroll.min(app.shown.len().saturating_sub(ROWS_SHOWN));
    keep_visible(app);
    // An injection's status stays up for a while instead of being
    // replaced by the process count on the next refresh.
    let hold = app.busy
        || app
            .status_hold
            .is_some_and(|t| t.elapsed() < std::time::Duration::from_secs(30));
    if !hold {
        app.status = if app.shown.is_empty() {
            app.tone = Tone::Neutral;
            tr().no_process_status.into()
        } else {
            app.tone = Tone::Neutral;
            tr()
                .process_count_fmt
                .replace("{c}", &app.shown.len().to_string())
        };
    }
    changed || app.status != old_status
}

/// Takes the icons of the programs new to the list, frees those gone.
fn refresh_icons(app: &mut App, new: Vec<(u32, String, isize)>) {
    app.icons.retain(|pid, (exe, icon)| {
        let kept = app.shown.iter().any(|p| p.pid == *pid && p.exe == *exe);
        if !kept && !icon.is_null() {
            // SAFETY: an icon of ours, destroyed once as it leaves the map.
            unsafe { DestroyIcon(*icon) };
        }
        kept
    });
    app.icons.extend(new.into_iter().map(|(pid, exe, icon)| (pid, (exe, icon as HICON))));
}

fn keep_visible(app: &mut App) {
    if app.selected < app.scroll {
        app.scroll = app.selected;
    }
    if app.selected >= app.scroll + ROWS_SHOWN {
        app.scroll = app.selected + 1 - ROWS_SHOWN;
    }
}

fn inject_selected(app: &mut App) {
    if app.busy {
        return;
    }
    if let Some(exe) = &app.injected {
        app.status = tr().already_injected_fmt.replace("{c}", exe);
        app.tone = Tone::Neutral;
        return;
    }
    let Some(proc) = app.shown.get(app.selected) else {
        app.status = tr().select_first.into();
        app.tone = Tone::Err;
        return;
    };
    let pid = proc.pid;
    let exe = proc.exe.clone();
    // A process the picker does not know as a game port gets one
    // explicit confirmation: a misclick here writes into whatever the
    // row really is — the browser, the chat, the launcher — and the
    // trainer would run inside it.
    if !crate::favorite(&exe) {
        let text = tr().confirm_inject_fmt.replace("{c}", &exe);
        let wide_text: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
        let wide_title: Vec<u16> = tr()
            .confirm_inject_title
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        // MB_YESNO | MB_ICONWARNING | MB_SETFOREGROUND
        let answer = unsafe {
            MessageBoxW(
                app.hwnd,
                wide_text.as_ptr(),
                wide_title.as_ptr(),
                box_style(0x4 | 0x30 | 0x1_0000),
            )
        };
        if answer != 6 {
            // Refused: nothing happens, the status simply stays put.
            return;
        }
    }
    if has_trainer_module(pid) {
        app.status = tr().already_loaded_fmt.replace("{c}", &exe);
        app.tone = Tone::Err;
        log_line(&format!(
            "injector: [{E_LOADED}] process {pid} already has CptnTrainer.dll loaded; injection skipped"
        ));
        return;
    }
    // The remote thread's wait runs on its own thread — the window
    // stays responsive and the result lands on the next timer tick.
    let (tx, rx) = std::sync::mpsc::channel();
    app.rx = Some(rx);
    app.busy = true;
    app.tone = Tone::Neutral;
    app.status = tr().injecting_fmt.replace("{c}", &exe);
    log_injection();
    std::thread::spawn(move || {
        // One trainer at a time, system-wide: another process already
        // carrying the DLL refuses this injection (INJ-11).
        let result = match trainer_elsewhere(pid) {
            Some(other) => Err(format!(
                "[{E_ANYWHERE}] CptnTrainer.dll is already injected in {} (pid {}) — only one instance is allowed. Close it first.",
                other.exe, other.pid
            )),
            None => stage_dll()
                .map_err(|e| format!("[{E_STAGE}] cannot stage CptnTrainer.dll: {e}"))
                .and_then(|dll| inject(pid, &dll)),
        };
        let _ = tx.send((exe, result));
    });
    unsafe {
        InvalidateRect(app.hwnd, null_mut(), 1);
        UpdateWindow(app.hwnd);
    }
}

// ---------------------------------------------------------------------
// Painting.
// ---------------------------------------------------------------------

// The window paints through a memory bitmap: every panel, row and
// letter lands off-screen first and the finished frame is copied over
// in one BitBlt — the animation timer repaints up to sixty times a
// second, and without this each repaint would flash the background
// through the half-drawn page.
unsafe fn draw(hwnd: HWND, app: &mut App) {
    let mut ps: PAINTSTRUCT = std::mem::zeroed();
    let dc = BeginPaint(hwnd, &mut ps);
    let mut client: RECT = std::mem::zeroed();
    GetClientRect(hwnd, &mut client);
    let (w, h) = (client.right, client.bottom);
    if app.backdrop.is_null() {
        app.backdrop = paint_backdrop(dc, w, h, app.scale, app.logo.as_ref());
    }
    let mem = gdi::CreateCompatibleDC(dc);
    let bmp = if mem.is_null() { null_mut() } else { gdi::CreateCompatibleBitmap(dc, w, h) };
    if mem.is_null() || bmp.is_null() {
        // Out of GDI memory the frame simply does not paint — better a
        // blank beat than a cascade of draws into a null device.
        if !mem.is_null() {
            gdi::DeleteDC(mem);
        }
        EndPaint(hwnd, &ps);
        return;
    }
    let old_bmp = SelectObject(mem, bmp as HGDIOBJ);
    blit_backdrop(mem, app.backdrop, w, h);
    SetBkMode(mem, TRANSPARENT as i32);
    let s = app.scale;

    draw_sidebar(mem, s, app);
    draw_header(mem, s, app);
    match app.tab {
        Tab::Inject => draw_inject_page(mem, s, app),
        Tab::Download => draw_download_page(mem, s, app),
        Tab::Install => draw_install_page(mem, s, app),
        Tab::Mods => draw_mods_page(mem, s, app),
    }
    // The dropdown paints last — over the page, like any popup.
    if app.lang_open {
        draw_dropdown(mem, s, app);
    }

    gdi::BitBlt(dc, 0, 0, w, h, mem, 0, 0, gdi::SRCCOPY);
    SelectObject(mem, old_bmp);
    DeleteObject(bmp as HGDIOBJ);
    gdi::DeleteDC(mem);
    EndPaint(hwnd, &ps);
}

/// Copies the part of the window that never changes.
unsafe fn blit_backdrop(dc: HDC, backdrop: gdi::HBITMAP, w: i32, h: i32) {
    let from = gdi::CreateCompatibleDC(dc);
    if backdrop.is_null() || from.is_null() {
        fill(dc, &RECT { left: 0, top: 0, right: w, bottom: h }, BG);
    } else {
        let old = SelectObject(from, backdrop as HGDIOBJ);
        gdi::BitBlt(dc, 0, 0, w, h, from, 0, 0, gdi::SRCCOPY);
        SelectObject(from, old);
    }
    if !from.is_null() {
        gdi::DeleteDC(from);
    }
}

/// The backdrop, painted once: the sidebar with its branding, and the
/// sunset over the bay behind the page's title.
unsafe fn paint_backdrop(dc: HDC, w: i32, h: i32, s: f32, logo: Option<&Image>) -> gdi::HBITMAP {
    let mem = gdi::CreateCompatibleDC(dc);
    if mem.is_null() {
        return null_mut();
    }
    let bmp = gdi::CreateCompatibleBitmap(dc, w, h);
    if bmp.is_null() {
        gdi::DeleteDC(mem);
        return null_mut();
    }
    let old = SelectObject(mem, bmp as HGDIOBJ);
    SetBkMode(mem, TRANSPARENT as i32);
    fill(mem, &RECT { left: 0, top: 0, right: w, bottom: h }, BG);
    paint_sunset(mem, w, s);

    let side = RECT { left: 0, top: 0, right: px(s, SIDE_W), bottom: h };
    fill(mem, &side, SIDE);
    fill(mem, &RECT { left: side.right - 1, top: 0, right: side.right, bottom: h }, PANEL_EDGE);
    if let Some(logo) = logo {
        Canvas::new(mem).image(logo, px(s, 20), px(s, 26), px(s, 58));
    }
    put(mem, s, 90, 26, 130, "CPTN", 24, BOLD, 2, Align::Left, WHITE);
    put(mem, s, 90, 54, 130, "TRAINER", 24, BOLD, 2, Align::Left, PINK);
    let version = concat!("v", env!("CARGO_PKG_VERSION"));
    put(mem, s, 24, H - 48, SIDE_W - 48, version, 22, BOLD, 0, Align::Left, SOFT);
    SelectObject(mem, old);
    gdi::DeleteDC(mem);
    bmp
}

/// The picture: a dusk sky, the striped sun, a skyline and two palms.
unsafe fn paint_sunset(dc: HDC, w: i32, s: f32) {
    let left = px(s, SIDE_W);
    let bottom = px(s, HERO_H);
    let sky = RECT { left, top: 0, right: w, bottom };
    let rgn = gdi::CreateRectRgn(sky.left, sky.top, sky.right, sky.bottom);
    gdi::SelectClipRgn(dc, rgn);
    gradient(dc, &sky, SKY_TOP, SKY_LOW);

    let c = Canvas::new(dc);
    let at = |x: i32, y: i32| ((SIDE_W + x) as f32 * s, y as f32 * s);
    let (sun_x, sun_y) = at(506, 122);
    for (radius, veil) in [(88.0, 0.10), (72.0, 0.14)] {
        c.disc(sun_x, sun_y, radius * s, Fill::Veil(PINK, veil));
    }
    c.disc(sun_x, sun_y, 56.0 * s, Fill::Down(ORANGE, PINK));
    // The sun's slits, wider as they go down, in the sky's own colour there.
    for (y, thick) in [(108, 2), (118, 3), (129, 4), (141, 6)] {
        let slit = RECT {
            left: px(s, SIDE_W + 442),
            top: px(s, y),
            right: px(s, SIDE_W + 570),
            bottom: px(s, y + thick),
        };
        c.round(&slit, 0, Fill::Flat(blend(SKY_TOP, SKY_LOW, y as f32 / HERO_H as f32)));
    }
    // The skyline, far then near: x, width, height.
    for (color, towers) in [
        (blend(SKY_LOW, BG, 0.45), [(402, 22, 32), (424, 18, 46), (442, 20, 26), (560, 22, 44), (588, 36, 30), (632, 20, 54), (660, 40, 36)]),
        (blend(SKY_LOW, BG, 0.75), [(412, 16, 20), (436, 18, 30), (454, 34, 16), (488, 28, 12), (540, 30, 24), (606, 26, 38), (700, 44, 26)]),
    ] {
        for (x, wide, high) in towers {
            let tower = RECT {
                left: px(s, SIDE_W + x),
                top: px(s, HERO_H - high),
                right: px(s, SIDE_W + x + wide),
                bottom,
            };
            c.round(&tower, 0, Fill::Flat(color));
        }
    }
    palm(&c, s, SIDE_W + 676, HERO_H + 4, 92, 1.0);
    palm(&c, s, SIDE_W + 428, HERO_H + 4, 72, -0.7);
    drop(c);
    gdi::SelectClipRgn(dc, null_mut());
    DeleteObject(rgn as HGDIOBJ);
    // The horizon, a thin neon line.
    let line = RECT { left, top: bottom - px(s, 2).max(2), right: w, bottom };
    Canvas::new(dc).round(&line, 0, Fill::Across(PINK, ORANGE));
}

/// A palm's silhouette from its foot, `lean` bending the trunk.
unsafe fn palm(c: &Canvas, s: f32, x: i32, y: i32, high: i32, lean: f32) {
    let (x, y, high) = (x as f32 * s, y as f32 * s, high as f32 * s);
    let trunk: Vec<(f32, f32)> = (0..=10)
        .map(|i| {
            let t = i as f32 / 10.0;
            (x + lean * high * 0.22 * t * t, y - high * t)
        })
        .collect();
    c.stroke(&trunk, BG, high * 0.05);
    let (tx, ty) = trunk[10];
    // Each leaf: out from the head, then falling.
    for (dx, dy, fall) in [
        (-0.42, -0.02, 0.24),
        (-0.36, -0.18, 0.16),
        (-0.16, -0.26, 0.04),
        (0.16, -0.26, 0.04),
        (0.36, -0.18, 0.16),
        (0.42, -0.02, 0.24),
    ] {
        let (mut upper, mut lower) = (Vec::new(), Vec::new());
        for i in 0..=8 {
            let t = i as f32 / 8.0;
            let px = tx + dx * high * t;
            let py = ty + (dy * t * 1.6 + fall * t * t * 1.8) * high;
            let body = (t * (1.0 - t)).sqrt() * high * 0.055;
            upper.push((px, py - body));
            lower.push((px, py + body));
        }
        lower.reverse();
        upper.extend(lower);
        c.polygon(&upper, Fill::Flat(BG));
    }
}

/// The sidebar's moving part: the three pages and the downloads at work.
unsafe fn draw_sidebar(dc: HDC, s: f32, app: &App) {
    // The light slides to the page shown.
    let y = NAV_Y as f32 + NAV_STEP as f32 * app.tab_pos;
    let top = (y * s).round() as i32;
    let lit = RECT { left: px(s, NAV_X), top, right: px(s, NAV_X + NAV_W), bottom: top + px(s, NAV_H) };
    {
        let c = Canvas::new(dc);
        c.round(&lit, px(s, 12), Fill::Across(blend(SIDE, PINK, 0.34), blend(SIDE, PINK, 0.08)));
        let bar = RECT { left: lit.left, top: top + px(s, 13), right: lit.left + px(s, 4), bottom: lit.bottom - px(s, 13) };
        c.round(&bar, px(s, 2), Fill::Down(PINK, ORANGE));
    }
    for (i, tab) in TABS.into_iter().enumerate() {
        let y = NAV_Y + NAV_STEP * i as i32;
        let label = match tab {
            Tab::Inject => tr().tab_inject,
            Tab::Download => tr().tab_download,
            Tab::Install => tr().tab_install,
            Tab::Mods => tr().tab_mods,
        };
        let on = app.tab == tab || app.hover == Hover::Tab(tab);
        let color = if on { WHITE } else { SOFT };
        let sign = match tab {
            // The favorites' star shines under the cursor too.
            Tab::Mods if on => YELLOW,
            _ if app.tab == tab => ORANGE,
            _ => color,
        };
        nav_icon(dc, s, tab, NAV_X + 34, y + NAV_H / 2, sign);
        put(dc, s, NAV_X + 62, y + 16, NAV_W - 72, label, 17, SEMI, 0, Align::Left, color);
        // A newer pack shows from the other pages too.
        if tab == Tab::Download && app.newer {
            Canvas::new(dc).disc((NAV_X + 48) as f32 * s, (y + 15) as f32 * s, 5.0 * s, Fill::Flat(ORANGE));
        }
    }
    // A download still shows here from the other pages.
    if app.tab == Tab::Download {
        return;
    }
    let mut y = MINI_Y;
    for pack in downloads::PACKS {
        let view = downloads::view(pack);
        if !view.running() {
            continue;
        }
        let share = view.share().map_or(String::new(), percent);
        put(dc, s, 24, y, SIDE_W - 100, pack_title(pack), 13, SEMI, 0, Align::Left, SOFT);
        put(dc, s, SIDE_W - 24, y, 60, &share, 13, SEMI, 0, Align::Right, WHITE);
        bar(dc, s, 24, y + 24, SIDE_W - 48, 8, app.bars[pack as usize], SIDE);
        y += MINI_STEP;
    }
}

/// A page's sign, drawn: a bolt, a falling arrow, a box, a star.
unsafe fn nav_icon(dc: HDC, s: f32, tab: Tab, cx: i32, cy: i32, color: COLORREF) {
    let c = Canvas::new(dc);
    let at = |x: f32, y: f32| ((cx as f32 + x) * s, (cy as f32 + y) * s);
    match tab {
        Tab::Inject => {
            let bolt = [at(2.0, -11.0), at(-8.0, 2.0), at(-1.0, 2.0), at(-3.0, 11.0), at(8.0, -3.0), at(1.0, -3.0)];
            c.polygon(&bolt, Fill::Flat(color));
        }
        Tab::Download => arrow(&c, s, cx as f32, cy as f32, 1.0, color),
        Tab::Install => {
            let w = 2.2 * s;
            c.stroke(&[at(-9.0, -5.0), at(0.0, -10.0), at(9.0, -5.0), at(9.0, 5.0), at(0.0, 10.0), at(-9.0, 5.0), at(-9.0, -5.0)], color, w);
            c.stroke(&[at(-9.0, -5.0), at(0.0, 0.0), at(9.0, -5.0)], color, w);
            c.stroke(&[at(0.0, 0.0), at(0.0, 10.0)], color, w);
        }
        Tab::Mods => c.polygon(&star_shape(cx as f32 * s, cy as f32 * s, 11.5 * s), Fill::Flat(color)),
    }
}

/// A five-pointed star's outline, `size` from its middle to a tip.
fn star_shape(cx: f32, cy: f32, size: f32) -> [(f32, f32); 10] {
    std::array::from_fn(|i| {
        let reach = if i % 2 == 0 { size } else { size * 0.45 };
        let turn = std::f32::consts::PI * (i as f32 / 5.0 - 0.5);
        (cx + reach * turn.cos(), cy + reach * turn.sin())
    })
}

/// An arrow falling into a tray.
unsafe fn arrow(c: &Canvas, s: f32, cx: f32, cy: f32, size: f32, color: COLORREF) {
    let at = |x: f32, y: f32| ((cx + x * size) * s, (cy + y * size) * s);
    let w = 2.4 * s * size;
    c.stroke(&[at(0.0, -10.0), at(0.0, 3.0)], color, w);
    c.stroke(&[at(-5.0, -2.0), at(0.0, 3.0), at(5.0, -2.0)], color, w);
    c.stroke(&[at(-9.0, 4.0), at(-9.0, 9.0), at(9.0, 9.0), at(9.0, 4.0)], color, w);
}

/// The header: the page's title over the picture, the update and
/// language pills on its right.
unsafe fn draw_header(dc: HDC, s: f32, app: &App) {
    let (title, line) = match app.tab {
        Tab::Inject => (tr().tab_inject, tr().inject_explainer),
        Tab::Download => (tr().tab_download, tr().download_explainer),
        Tab::Install => (tr().tab_install, tr().tagline),
        Tab::Mods => (tr().tab_mods, tr().mods_explainer),
    };
    put(dc, s, X0, 52, 390, title, 36, BOLD, 0, Align::Left, WHITE);
    let under = RECT { left: X0, top: 100, right: X0 + 360, bottom: 144 };
    paragraph(dc, s, under, line, 15, 400, blend(SOFT, WHITE, 0.5));

    // Not while a pack comes in: the update restarts the launcher.
    let ready = app.update_rx.is_none() && !downloads::any_running();
    let label = if app.update_rx.is_some() { "UPDATE…" } else { "UPDATE" };
    pill(dc, s, DISCORD_X, DISCORD_W, BLURPLE, app.fades[FADE_DISCORD]);
    put(dc, s, DISCORD_X + DISCORD_W / 2, PILL_Y + 9, DISCORD_W - 20, "DISCORD", 13, BOLD, 1, Align::Center, WHITE);

    pill(dc, s, UPD_X, UPD_W, BTN_IDLE, app.fades[FADE_UPDATE] * f32::from(ready));
    put(dc, s, UPD_X + UPD_W / 2, PILL_Y + 9, UPD_W - 20, label, 13, BOLD, 1, Align::Center, if ready { WHITE } else { MUTED });

    pill(dc, s, LANG_X, LANG_W, BTN_IDLE, app.fades[FADE_LANG]);
    draw_flag(dc, s, LANG_X + 16, PILL_Y + 12, lang::current());
    let word = match lang::current() {
        Lang::En => "EN",
        Lang::Fr => "FR",
        Lang::Es => "ES",
        Lang::Tr => "TR",
        Lang::Zh => "简",
        Lang::ZhHant => "繁",
        Lang::De => "DE",
        Lang::Pt => "PT",
        Lang::Ru => "RU",
        Lang::Ar => "AR",
    };
    put(dc, s, LANG_X + 42, PILL_Y + 9, 30, word, 14, SEMI, 0, Align::Left, WHITE);
    let c = Canvas::new(dc);
    let at = |x: i32, y: i32| ((LANG_X + x) as f32 * s, (PILL_Y + y) as f32 * s);
    c.stroke(&[at(73, 16), at(77, 20), at(81, 16)], SOFT, 1.8 * s);
}

unsafe fn pill(dc: HDC, s: f32, x: i32, w: i32, color: COLORREF, fade: f32) {
    let rect = area(s, x, PILL_Y, w, PILL_H);
    let c = Canvas::new(dc);
    c.round(&rect, px(s, PILL_H / 2), Fill::Flat(blend(color, WHITE, 0.12 * fade)));
    c.outline(&rect, px(s, PILL_H / 2), blend(PANEL_EDGE, PINK, 0.3 + 0.5 * fade), s);
}

/// A panel of the page.
unsafe fn card(dc: HDC, s: f32, x: i32, y: i32, w: i32, h: i32) {
    let rect = area(s, x, y, w, h);
    let c = Canvas::new(dc);
    c.round(&rect, px(s, 16), Fill::Flat(PANEL));
    c.outline(&rect, px(s, 16), PANEL_EDGE, s);
}

/// The Injection page: the process list, the status line, the big
/// Inject button — the launcher's home.
unsafe fn draw_inject_page(dc: HDC, s: f32, app: &App) {
    card(dc, s, X0, TOP, PAGE_W, LIST_BOTTOM - TOP + 8);
    let end = (app.scroll + ROWS_SHOWN).min(app.shown.len());
    for (visible_i, i) in (app.scroll..end).enumerate() {
        let p = &app.shown[i];
        let y = LIST_TOP + visible_i as i32 * ROW_H;
        let selected = i == app.selected;
        let fav = favorite(&p.exe);
        let game = app.ports.contains(&p.pid);
        {
            let c = Canvas::new(dc);
            let rect = area(s, X0 + 8, y + 2, PAGE_W - 28, ROW_H - 4);
            if selected {
                c.round(&rect, px(s, 10), Fill::Across(blend(PANEL, PINK, 0.36), blend(PANEL, PINK, 0.10)));
                let mark = area(s, X0 + 8, y + 12, 4, ROW_H - 24);
                c.round(&mark, px(s, 2), Fill::Down(PINK, ORANGE));
            } else if app.hover == Hover::Row(i) {
                c.round(&rect, px(s, 10), Fill::Flat(blend(PANEL, WHITE, 0.06)));
            }
        }
        match app.icons.get(&p.pid) {
            Some((_, icon)) if !icon.is_null() => {
                DrawIconEx(dc, px(s, X0 + 24), px(s, y + 9), *icon, px(s, 28), px(s, 28), 0, null_mut(), DI_NORMAL);
            }
            _ => {
                let c = Canvas::new(dc);
                c.round(&area(s, X0 + 24, y + 9, 28, 28), px(s, 8), Fill::Flat(blend(PANEL, WHITE, 0.10)));
            }
        }
        let color = if selected || fav || game { WHITE } else { SOFT };
        let weight = if selected || fav { SEMI } else { 400 };
        put(dc, s, X0 + 66, y + 12, PAGE_W - 240, &p.exe, 17, weight, 0, Align::Left, color);
        // A star for the known game programs, a diamond for what looks like one.
        let (mx, my) = ((X1 - 124) as f32 * s, (y + ROW_H / 2) as f32 * s);
        if fav {
            let point = |i: i32| {
                let (sin, cos) = (i as f32 * std::f32::consts::PI / 5.0).sin_cos();
                let radius = if i % 2 == 0 { 9.0 } else { 3.9 } * s;
                (mx + radius * sin, my - radius * cos)
            };
            Canvas::new(dc).polygon(&(0..10).map(point).collect::<Vec<_>>(), Fill::Flat(ORANGE));
        } else if game {
            let d = 6.5 * s;
            Canvas::new(dc).polygon(&[(mx, my - d), (mx + d, my), (mx, my + d), (mx - d, my)], Fill::Flat(PINK));
        }
        put(dc, s, X1 - 32, y + 15, 80, &p.pid.to_string(), 13, 400, 0, Align::Right, MUTED);
    }
    if app.listed && app.shown.is_empty() {
        let middle = (LIST_TOP + LIST_BOTTOM) / 2 - 12;
        put(dc, s, (X0 + X1) / 2, middle, PAGE_W - 60, tr().no_processes, 18, 400, 0, Align::Center, MUTED);
    }
    // A slim scroll thumb, only when the list overflows.
    if app.shown.len() > ROWS_SHOWN {
        let track_h = LIST_BOTTOM - LIST_TOP;
        let thumb_h = ((track_h as f32 * ROWS_SHOWN as f32 / app.shown.len() as f32) as i32).max(30);
        let max_scroll = (app.shown.len() - ROWS_SHOWN) as f32;
        let top = LIST_TOP + ((track_h - thumb_h) as f32 * app.scroll as f32 / max_scroll) as i32;
        Canvas::new(dc).round(&area(s, X1 - 13, top, 5, thumb_h), px(s, 2), Fill::Flat(blend(PANEL_EDGE, PINK, 0.45)));
    }

    // The status: a tone dot and up to two lines.
    let dot = if app.busy { ORANGE } else { tone_color(&app.tone, MUTED) };
    status_line(dc, s, STATUS_Y, 42, &app.status, dot, tone_color(&app.tone, SOFT));

    let (label, enabled) = if app.injected.is_some() {
        (tr().injected_btn, false)
    } else if app.busy {
        (tr().injecting_btn, true)
    } else {
        (tr().inject_btn, true)
    };
    let look = if enabled { Look::Main } else { Look::Off };
    button(dc, s, (X0, INJBTN_Y, PAGE_W, INJBTN_H), label, 21, look, app.fades[FADE_INJECT]);
    put(dc, s, (X0 + X1) / 2, INJBTN_Y + INJBTN_H + 16, PAGE_W, tr().inject_hint, 14, 400, 0, Align::Center, MUTED);
}

/// A dot and its text, over at most `h`.
unsafe fn status_line(dc: HDC, s: f32, y: i32, h: i32, text: &str, dot: COLORREF, color: COLORREF) {
    Canvas::new(dc).disc((X0 + 10) as f32 * s, (y + 11) as f32 * s, 5.0 * s, Fill::Flat(dot));
    paragraph(dc, s, RECT { left: X0 + 28, top: y, right: X1, bottom: y + h }, text, 16, 400, color);
}

fn pack_title(pack: Pack) -> &'static str {
    match pack {
        Pack::Previews => tr().previews_title,
        Pack::Emotes => tr().emotes_title,
    }
}

fn percent(share: f32) -> String {
    format!("{} %", (share * 100.0).floor() as i32)
}

fn megabytes(bytes: f64) -> String {
    let text = format!("{:.1}", bytes / 1_048_576.0);
    // The comma where the language writes one.
    if matches!(lang::current(), Lang::En | Lang::Zh | Lang::ZhHant | Lang::Ar) { text } else { text.replace('.', ",") }
}

/// The Downloads page: a card per pack, each with its own bar.
unsafe fn draw_download_page(dc: HDC, s: f32, app: &App) {
    for pack in downloads::PACKS {
        draw_pack(dc, s, app, pack, TOP + CARD_STEP * pack as i32);
    }
    let at = downloads::folder();
    let line = tr().files_go_fmt.replace("{c}", &at.to_string_lossy());
    put(dc, s, (X0 + X1) / 2, TOP + CARD_STEP * 2 - 6, PAGE_W, &line, 14, 400, 0, Align::Center, MUTED);

    card(dc, s, X0, SAVES_Y, PAGE_W, SAVES_H);
    let left = X0 + 22;
    let room = DLBTN_X - 18 - left;
    put(dc, s, left, SAVES_Y + 10, room, "SaveManager VI", 18, BOLD, 0, Align::Left, WHITE);
    put(dc, s, left, SAVES_Y + 35, room, tr().saves_desc, 15, 400, 0, Align::Left, SOFT);
    button(dc, s, SAVES_BTN, tr().open_page_btn, 15, Look::Quiet, app.fades[FADE_SAVES]);
}

unsafe fn draw_pack(dc: HDC, s: f32, app: &App, pack: Pack, y: i32) {
    let view = downloads::view(pack);
    let running = view.running();
    let have = app.have[pack as usize];
    let newer = have > 0 && pack == Pack::Previews && app.newer;
    card(dc, s, X0, y, PAGE_W, CARD_H);
    pack_picture(dc, s, pack, X0 + 22, y + 22);

    let left = X0 + 112;
    let room = DLBTN_X - 18 - left;
    let about = match pack {
        Pack::Previews => tr().previews_desc,
        Pack::Emotes => tr().emotes_desc,
    };
    put(dc, s, left, y + 20, room, pack_title(pack), 22, BOLD, 0, Align::Left, WHITE);
    paragraph(dc, s, RECT { left, top: y + 52, right: left + room, bottom: y + 116 }, about, 15, 400, SOFT);
    let (label, look) = if running {
        (tr().cancel_btn, Look::Quiet)
    } else if newer {
        (tr().pack_update_btn, Look::Main)
    } else if have > 0 {
        (tr().again_btn, Look::Quiet)
    } else {
        (tr().download_btn, Look::Main)
    };
    let fade = app.fades[FADE_PACKS + pack as usize];
    button(dc, s, (DLBTN_X, y + DLBTN_DY, DLBTN_W, DLBTN_H), label, 15, look, fade);

    let (l, r) = (X0 + 22, X1 - 22);
    if running {
        bar(dc, s, l, y + 126, r - l, 18, app.bars[pack as usize], PANEL);
        let under = y + 154;
        let share = view.share().map(percent);
        match view.phase {
            Phase::Downloading => {
                let mb = tr().megabytes;
                let done = megabytes(view.done as f64);
                let size = if view.total > 0 {
                    format!("{done} / {} {mb}", megabytes(view.total as f64))
                } else {
                    format!("{done} {mb}")
                };
                put(dc, s, l, under, 130, share.as_deref().unwrap_or("…"), 28, BOLD, 0, Align::Left, WHITE);
                put(dc, s, (l + r) / 2, under + 8, 300, &size, 18, SEMI, 0, Align::Center, SOFT);
                put(dc, s, r, under + 8, 180, &format!("{} {mb}/s", megabytes(view.speed)), 18, SEMI, 0, Align::Right, ORANGE);
            }
            Phase::Extracting => {
                put(dc, s, l, under, 130, share.as_deref().unwrap_or("…"), 28, BOLD, 0, Align::Left, WHITE);
                put(dc, s, (l + r) / 2, under + 8, 300, tr().extracting, 18, SEMI, 0, Align::Center, SOFT);
            }
            _ => put(dc, s, l, under + 4, r - l, tr().connecting, 18, SEMI, 0, Align::Left, SOFT),
        }
        return;
    }
    fill(dc, &area(s, l, y + 126, r - l, 1), PANEL_EDGE);
    let has = match pack {
        _ if have == 0 => tr().pack_none.to_owned(),
        Pack::Previews => tr().previews_have_fmt.replace("{c}", &have.to_string()),
        Pack::Emotes => tr().emotes_have.to_owned(),
    };
    let (text, color) = match view.phase {
        Phase::Idle | Phase::Done if newer => (format!("{}\n{has}", tr().pack_newer), ORANGE),
        Phase::Done if pack == Pack::Previews => (format!("{}\n{has}", tr().pack_done), GREEN),
        Phase::Done => (tr().pack_done.to_owned(), GREEN),
        Phase::DoneToImport => (tr().pack_import.to_owned(), GREEN),
        Phase::NotOnline => (tr().not_online.to_owned(), ORANGE),
        Phase::Cancelled => (tr().pack_cancelled.to_owned(), SOFT),
        Phase::Failed(e) => (tr().pack_failed_fmt.replace("{e}", &e), RED),
        _ => (has, if have > 0 { GREEN } else { MUTED }),
    };
    Canvas::new(dc).disc((l + 7) as f32 * s, (y + 151) as f32 * s, 5.0 * s, Fill::Flat(color));
    let place = RECT { left: l + 26, top: y + 140, right: r, bottom: y + CARD_H - 8 };
    paragraph(dc, s, place, &text, 16, 400, if color == MUTED { SOFT } else { color });
}

/// A pack's tile: a framed landscape, or a note.
unsafe fn pack_picture(dc: HDC, s: f32, pack: Pack, x: i32, y: i32) {
    let c = Canvas::new(dc);
    let tile = area(s, x, y, 72, 72);
    let at = |dx: f32, dy: f32| ((x as f32 + dx) * s, (y as f32 + dy) * s);
    match pack {
        Pack::Previews => {
            c.round(&tile, px(s, 18), Fill::Down(rgb(88, 70, 214), PINK));
            c.outline(&area(s, x + 16, y + 19, 40, 34), px(s, 6), WHITE, 3.0 * s);
            let (sx, sy) = at(28.0, 30.0);
            c.disc(sx, sy, 4.0 * s, Fill::Flat(WHITE));
            c.polygon(&[at(20.0, 49.0), at(32.0, 37.0), at(38.0, 43.0), at(44.0, 34.0), at(53.0, 49.0)], Fill::Flat(WHITE));
        }
        Pack::Emotes => {
            c.round(&tile, px(s, 18), Fill::Down(PINK, ORANGE));
            c.stroke(&[at(29.0, 49.0), at(29.0, 24.0), at(50.0, 19.0), at(50.0, 44.0)], WHITE, 4.0 * s);
            for (dx, dy) in [(24.0, 49.0), (45.0, 44.0)] {
                let (nx, ny) = at(dx, dy);
                c.disc(nx, ny, 7.0 * s, Fill::Flat(WHITE));
            }
        }
    }
}

/// The page of the mods CptnMath likes: what each one is, and its releases on GitHub.
unsafe fn draw_mods_page(dc: HDC, s: f32, app: &App) {
    // The cards are clipped to their band so a scrolled one never paints over
    // the header or the sidebar.
    let rgn = gdi::CreateRectRgn(px(s, X0 - 8), px(s, MODS_TOP), px(s, X1 + 10), px(s, MODS_BOTTOM));
    gdi::SelectClipRgn(dc, rgn);
    for m in MODS {
        let y = TOP + MOD_STEP * m as i32 - app.mods_scroll;
        card(dc, s, X0, y, PAGE_W, MOD_H);
        mod_picture(dc, s, m, X0 + 22, y + 14);
        let left = X0 + 112;
        let room = DLBTN_X - 18 - left;
        put(dc, s, left, y + 20, room, m.name(), 22, BOLD, 0, Align::Left, WHITE);
        put(dc, s, left, y + 50, room, m.repo(), 14, 400, 0, Align::Left, MUTED);
        let line = match app.mod_fresh[m as usize] {
            Fresh::Age(days) => Some((ago_text(days), if days <= 30 { GREEN } else { MUTED })),
            Fresh::Pending => Some((tr().fresh_checking.to_owned(), MUTED)),
            Fresh::Hidden => None,
        };
        if let Some((ftext, fcolor)) = line {
            put(dc, s, left, y + 72, room, &ftext, 13, SEMI, 0, Align::Left, fcolor);
        }
        let place = (DLBTN_X, y + MOD_BTN_DY, DLBTN_W, DLBTN_H);
        button(dc, s, place, tr().open_page_btn, 15, Look::Main, app.fades[FADE_MODS + m as usize]);
        fill(dc, &area(s, X0 + 22, y + 98, PAGE_W - 44, 1), PANEL_EDGE);
        let about = RECT { left: X0 + 22, top: y + 108, right: X1 - 22, bottom: y + MOD_H - 8 };
        paragraph(dc, s, about, m.about(), 16, 400, SOFT);
    }
    gdi::SelectClipRgn(dc, null_mut());
    DeleteObject(rgn as HGDIOBJ);
    // The scroll bar, only when the cards overflow.
    let max = mods_max_scroll();
    if max > 0 {
        let track = MODS_BOTTOM - MODS_TOP;
        let content = MOD_STEP * (MODS.len() as i32 - 1) + MOD_H;
        let thumb = (track * track / content).clamp(30, track);
        let top = MODS_TOP + ((track - thumb) as f32 * app.mods_scroll as f32 / max as f32) as i32;
        Canvas::new(dc).round(&area(s, X1 - 6, top, 5, thumb), px(s, 2), Fill::Flat(blend(PANEL_EDGE, PINK, 0.45)));
    }
}

/// A mod's tile: a die, a cup, or a map's pin.
unsafe fn mod_picture(dc: HDC, s: f32, m: Mod, x: i32, y: i32) {
    let c = Canvas::new(dc);
    let tile = area(s, x, y, 72, 72);
    let at = |dx: f32, dy: f32| ((x as f32 + dx) * s, (y as f32 + dy) * s);
    match m {
        Mod::ScamDuel => {
            let (top, low) = (rgb(20, 168, 132), rgb(18, 92, 128));
            c.round(&tile, px(s, 18), Fill::Down(top, low));
            c.round(&area(s, x + 17, y + 17, 38, 38), px(s, 9), Fill::Flat(WHITE));
            for (dx, dy) in [(27.0, 27.0), (45.0, 27.0), (36.0, 36.0), (27.0, 45.0), (45.0, 45.0)] {
                let (px, py) = at(dx, dy);
                c.disc(px, py, 3.6 * s, Fill::Flat(low));
            }
        }
        Mod::Achievements => {
            c.round(&tile, px(s, 18), Fill::Down(ORANGE, rgb(196, 74, 60)));
            for (outer, inner) in [(16.0, 24.0), (56.0, 48.0)] {
                c.stroke(&[at(inner, 23.0), at(outer, 23.0), at(outer, 31.0), at(inner, 38.0)], WHITE, 3.0 * s);
            }
            c.polygon(
                &[at(23.0, 17.0), at(49.0, 17.0), at(48.0, 33.0), at(43.0, 41.0), at(36.0, 44.0), at(29.0, 41.0), at(24.0, 33.0)],
                Fill::Flat(WHITE),
            );
            c.stroke(&[at(36.0, 43.0), at(36.0, 52.0)], WHITE, 4.0 * s);
            c.stroke(&[at(26.0, 54.0), at(46.0, 54.0)], WHITE, 4.0 * s);
        }
        Mod::Florida => {
            let (top, low) = (rgb(38, 150, 232), rgb(232, 72, 150));
            c.round(&tile, px(s, 18), Fill::Down(top, low));
            let (px, py) = at(36.0, 30.0);
            c.disc(px, py, 15.0 * s, Fill::Flat(WHITE));
            c.polygon(&[at(22.6, 36.8), at(49.4, 36.8), at(36.0, 57.0)], Fill::Flat(WHITE));
            c.disc(px, py, 6.0 * s, Fill::Flat(blend(top, low, 0.4)));
        }
        Mod::ModStore => {
            let (top, low) = (rgb(120, 94, 232), rgb(36, 150, 232));
            c.round(&tile, px(s, 18), Fill::Down(top, low));
            // A shop awning over an open door.
            c.round(&area(s, x + 18, y + 20, 36, 10), px(s, 3), Fill::Flat(WHITE));
            for k in 0..4 {
                let bx = 18.0 + k as f32 * 9.0;
                c.polygon(&[at(bx, 30.0), at(bx + 9.0, 30.0), at(bx + 6.0, 37.0), at(bx + 3.0, 37.0)], Fill::Flat(blend(top, low, 0.3)));
            }
            c.round(&area(s, x + 20, y + 30, 32, 26), px(s, 2), Fill::Flat(WHITE));
            c.round(&area(s, x + 31, y + 40, 10, 16), px(s, 1), Fill::Flat(blend(top, low, 0.45)));
        }
    }
}

/// A progress bar, `share` full.
#[allow(clippy::too_many_arguments)]
unsafe fn bar(dc: HDC, s: f32, x: i32, y: i32, w: i32, h: i32, share: f32, behind: COLORREF) {
    let c = Canvas::new(dc);
    let track = area(s, x, y, w, h);
    let radius = px(s, h) / 2;
    c.round(&track, radius, Fill::Flat(blend(behind, WHITE, 0.10)));
    let full = track.right - track.left;
    let done = (full as f32 * share.clamp(0.0, 1.0)).round() as i32;
    if done > 0 {
        // Never narrower than its own round ends.
        let right = track.left + done.max(track.bottom - track.top);
        c.round(&RECT { right, ..track }, radius, Fill::Across(PINK, ORANGE));
    }
}

/// Lines cut by hand, joined back into one text.
fn joined(lines: &[&str]) -> String {
    let gap = if matches!(lang::current(), Lang::Zh | Lang::ZhHant) { "" } else { " " };
    lines.iter().map(|l| l.trim()).collect::<Vec<_>>().join(gap)
}

/// The numbered steps, one paragraph each.
fn steps(lines: &[&str]) -> String {
    let mut out: Vec<Vec<&str>> = Vec::new();
    for line in lines {
        match out.last_mut() {
            Some(step) if !line.starts_with(|c: char| c.is_ascii_digit()) => step.push(line),
            _ => out.push(vec![line]),
        }
    }
    out.iter().map(|step| joined(step)).collect::<Vec<_>>().join("\n")
}

/// The Installation page: how it works, what to do, the compatibility
/// note, the status, and the two action buttons.
unsafe fn draw_install_page(dc: HDC, s: f32, app: &App) {
    let second = X0 + HALF_W + 16;
    for (x, title, text) in [
        (X0, tr().install_how_title, joined(&tr().install_how)),
        (second, tr().install_do_title, steps(&tr().install_steps)),
    ] {
        card(dc, s, x, TOP, HALF_W, HOW_H);
        put(dc, s, x + 20, TOP + 18, HALF_W - 40, &caps(title), 14, BOLD, 1, Align::Left, PINK);
        let body = RECT { left: x + 20, top: TOP + 48, right: x + HALF_W - 18, bottom: TOP + HOW_H - 12 };
        paragraph(dc, s, body, &text, 16, 400, SOFT);
    }
    // The compatibility note — the honest caveat about ports.
    let note = RECT { left: X0 + 4, top: NOTE_Y, right: X1, bottom: NOTE_Y + 44 };
    paragraph(dc, s, note, &joined(&tr().install_note), 15, 400, ORANGE);

    card(dc, s, X0, ISTATUS_Y, PAGE_W, ISTATUS_H);
    let (head, head_color, path, foot, foot_color) = match &app.dir {
        Some(dir) if installed_in(dir) => {
            let (state, color) =
                if app.outdated { (tr().outdated_status, ORANGE) } else { (tr().installed_status, GREEN) };
            let (foot, foot_color) = if app.carriers.is_empty() {
                (tr().no_loaders.to_owned(), ORANGE)
            } else {
                (tr().loaders_fmt.replace("{c}", &app.carriers.join(", ")), GREEN)
            };
            (state, color, dir.to_string_lossy().into_owned(), foot, foot_color)
        }
        Some(dir) => {
            (tr().missing_status, ORANGE, dir.to_string_lossy().into_owned(), tr().place_again.to_owned(), MUTED)
        }
        None => (tr().install_not_installed, SOFT, String::new(), String::new(), MUTED),
    };
    let (x, room) = (X0 + 20, PAGE_W - 40);
    put(dc, s, x, ISTATUS_Y + 12, room, &caps(tr().install_status_title), 14, BOLD, 1, Align::Left, PINK);
    put(dc, s, x, ISTATUS_Y + 34, room, head, 16, SEMI, 0, Align::Left, head_color);
    put(dc, s, x, ISTATUS_Y + 56, room, &path, 14, 400, 0, Align::Left, WHITE);
    put(dc, s, x, ISTATUS_Y + 77, room, &foot, 14, 400, 0, Align::Left, foot_color);

    // Over an older install the same button updates it in place.
    let label = if app.outdated { tr().update_install_btn } else { tr().install_btn };
    button(dc, s, (INSTALL_X, IBTN_Y, INSTALL_W, IBTN_H), label, 17, Look::Main, app.fades[FADE_INSTALL]);
    let fade = app.fades[FADE_UNINSTALL];
    button(dc, s, (UNINSTALL_X, IBTN_Y, UNINSTALL_W, IBTN_H), tr().uninstall_btn, 17, Look::Quiet, fade);
    if !app.install_status.is_empty() {
        let color = tone_color(&app.install_tone, SOFT);
        put(dc, s, X0, IBTN_Y + IBTN_H + 10, PAGE_W, &app.install_status, 14, 400, 0, Align::Left, color);
    }
}

/// The update boxes' lines in the languages that have no arm of their own
/// there; `None` for a language or a line without one.
fn update_line(lang: Lang, english: &str) -> Option<&'static str> {
    let at = match lang {
        Lang::De => 0,
        Lang::Pt => 1,
        Lang::Ru => 2,
        Lang::Ar => 3,
        _ => return None,
    };
    let lines: [&'static str; 4] = match english {
        "You already have the latest version." => [
            "Du hast bereits die neueste Version.",
            "Você já tem a versão mais recente.",
            "У вас уже последняя версия.",
            "لديك أحدث إصدار بالفعل.",
        ],
        "New version:" => ["Neue Version:", "Nova versão:", "Новая версия:", "إصدار جديد:"],
        "Download it and restart the injector?" => [
            "Herunterladen und den Injektor neu starten?",
            "Baixar e reiniciar o injetor?",
            "Скачать и перезапустить инжектор?",
            "هل تنزّله وتعيد تشغيل الحاقن؟",
        ],
        "No verifiable file in the release. Open its page?" => [
            "Keine prüfbare Datei im Release. Seite öffnen?",
            "Nenhum arquivo verificável na versão. Abrir a página?",
            "В релизе нет проверяемого файла. Открыть страницу?",
            "لا يوجد ملف يمكن التحقق منه في الإصدار. هل تفتح صفحته؟",
        ],
        "Updated, the injector restarts.\nIf you use Installation, press INSTALL again." => [
            "Aktualisiert, der Injektor startet neu.\nBei Nutzung der Installation erneut INSTALL klicken.",
            "Atualizado, o injetor vai reiniciar.\nSe usa a Instalação, aperte INSTALL de novo.",
            "Обновлено, инжектор перезапускается.\nЕсли пользуетесь установкой, снова нажмите INSTALL.",
            "تم التحديث وسيُعاد تشغيل الحاقن.\nإن كنت تستخدم التثبيت فاضغط INSTALL مجدداً.",
        ],
        "Update failed:" => ["Aktualisierung fehlgeschlagen:", "Falha na atualização:", "Ошибка обновления:", "فشل التحديث:"],
        "Open the releases page?" => [
            "Release-Seite öffnen?",
            "Abrir a página de versões?",
            "Открыть страницу релизов?",
            "هل تفتح صفحة الإصدارات؟",
        ],
        _ => return None,
    };
    Some(lines[at])
}

/// The language dropdown, open over the page: one row per language —
/// flag, name — the current one highlighted.
unsafe fn draw_dropdown(dc: HDC, s: f32, app: &App) {
    // The cascade: the card grows into its full height while the rows
    // drop in one after another.
    let full = DROP_ROW * lang::COUNT as i32 + DROP_PAD * 2;
    let grown = (full as f32 * app.drop_anim).round() as i32;
    {
        let rect = area(s, DROP_X, DROP_TOP, DROP_W, grown.max(4));
        let c = Canvas::new(dc);
        c.round(&rect, px(s, 14), Fill::Flat(POPUP));
        c.outline(&rect, px(s, 14), blend(PANEL_EDGE, PINK, 0.4), s);
    }
    for (row, name) in lang::NAMES.iter().enumerate() {
        let offset = DROP_PAD + row as i32 * DROP_ROW;
        if offset + DROP_ROW > grown {
            break;
        }
        let lang = lang::at(row);
        let y = DROP_TOP + offset;
        let highlight = if lang::current() == lang {
            Some(blend(POPUP, PINK, 0.3))
        } else if app.hover == Hover::Drop(row) {
            Some(blend(POPUP, WHITE, 0.10))
        } else {
            None
        };
        if let Some(color) = highlight {
            let rect = area(s, DROP_X + 6, y + 1, DROP_W - 12, DROP_ROW - 2);
            Canvas::new(dc).round(&rect, px(s, 9), Fill::Flat(color));
        }
        draw_flag(dc, s, DROP_X + 18, y + 12, lang);
        put(dc, s, DROP_X + 48, y + 7, DROP_W - 60, name, 16, 400, 0, Align::Left, WHITE);
    }
}

/// A language's flag, hand-drawn at 18×12 logical pixels — emoji flags
/// do not render in GDI, stripes and crosses do.
unsafe fn draw_flag(dc: HDC, s: f32, x: i32, y: i32, lang: Lang) {
    let w = px(s, 18);
    let h = px(s, 12);
    match lang {
        Lang::Fr => {
            // Three vertical stripes: blue, white, red.
            for (i, color) in [rgb(0, 85, 164), rgb(255, 255, 255), rgb(239, 65, 53)]
                .iter()
                .enumerate()
            {
                let rect = RECT {
                    left: px(s, x) + w * i as i32 / 3,
                    top: px(s, y),
                    right: px(s, x) + w * (i as i32 + 1) / 3,
                    bottom: px(s, y) + h,
                };
                fill(dc, &rect, *color);
            }
        }
        Lang::En => {
            // A simplified Union Jack: blue field, the white cross of
            // the superimposed saints, the red cross inside it — close
            // enough to read at this size.
            let base = RECT {
                left: px(s, x),
                top: px(s, y),
                right: px(s, x) + w,
                bottom: px(s, y) + h,
            };
            fill(dc, &base, rgb(1, 33, 105));
            let white_v = RECT {
                left: px(s, x) + w / 2 - px(s, 3),
                top: px(s, y),
                right: px(s, x) + w / 2 + px(s, 3),
                bottom: px(s, y) + h,
            };
            fill(dc, &white_v, rgb(255, 255, 255));
            let white_h = RECT {
                left: px(s, x),
                top: px(s, y) + h / 2 - px(s, 2),
                right: px(s, x) + w,
                bottom: px(s, y) + h / 2 + px(s, 2),
            };
            fill(dc, &white_h, rgb(255, 255, 255));
            let red_v = RECT {
                left: px(s, x) + w / 2 - px(s, 1),
                top: px(s, y),
                right: px(s, x) + w / 2 + px(s, 1),
                bottom: px(s, y) + h,
            };
            fill(dc, &red_v, rgb(200, 16, 46));
            let red_h = RECT {
                left: px(s, x),
                top: px(s, y) + h / 2 - px(s, 1),
                right: px(s, x) + w,
                bottom: px(s, y) + h / 2 + px(s, 1),
            };
            fill(dc, &red_h, rgb(200, 16, 46));
        }
        Lang::Es => {
            // Three horizontal stripes: red, a double yellow, red.
            for (i, color) in [
                rgb(170, 21, 27),
                rgb(241, 191, 0),
                rgb(241, 191, 0),
                rgb(170, 21, 27),
            ]
            .iter()
            .enumerate()
            {
                let rect = RECT {
                    left: px(s, x),
                    top: px(s, y) + h * i as i32 / 4,
                    right: px(s, x) + w,
                    bottom: px(s, y) + h * (i as i32 + 1) / 4,
                };
                fill(dc, &rect, *color);
            }
        }
        Lang::Tr => {
            // Türkiye: a red field, the white crescent — a white disc
            // partly covered by a red one — and the star beside it.
            let base = RECT {
                left: px(s, x),
                top: px(s, y),
                right: px(s, x) + w,
                bottom: px(s, y) + h,
            };
            fill(dc, &base, rgb(227, 10, 23));
            let cy = px(s, y) + h / 2;
            disc(dc, px(s, x) + w / 3, cy, (h / 3).max(2), rgb(255, 255, 255));
            disc(
                dc,
                px(s, x) + w / 3 + (h / 12).max(1),
                cy,
                (h * 5 / 18).max(1),
                rgb(227, 10, 23),
            );
            star(
                dc,
                px(s, x) + w * 3 / 5,
                cy,
                (h / 6).max(1),
                rgb(255, 255, 255),
            );
        }
        Lang::Zh => {
            // China: a red field, the big yellow star of the canton.
            let base = RECT {
                left: px(s, x),
                top: px(s, y),
                right: px(s, x) + w,
                bottom: px(s, y) + h,
            };
            fill(dc, &base, rgb(222, 41, 16));
            star(
                dc,
                px(s, x) + w / 4,
                px(s, y) + h / 3,
                (h / 4).max(2),
                rgb(255, 222, 0),
            );
        }
        Lang::ZhHant => {
            // Taiwan: a red field, the blue canton, the white sun a
            // plain disc at this size.
            let base = RECT {
                left: px(s, x),
                top: px(s, y),
                right: px(s, x) + w,
                bottom: px(s, y) + h,
            };
            fill(dc, &base, rgb(222, 41, 16));
            let canton = RECT {
                left: px(s, x),
                top: px(s, y),
                right: px(s, x) + w / 2,
                bottom: px(s, y) + h / 2,
            };
            fill(dc, &canton, rgb(0, 14, 149));
            disc(
                dc,
                px(s, x) + w / 4,
                px(s, y) + h / 4,
                (h / 8).max(1),
                rgb(255, 255, 255),
            );
        }
        Lang::De => stripes(dc, s, x, y, [rgb(0, 0, 0), rgb(221, 0, 0), rgb(255, 206, 0)]),
        Lang::Ru => stripes(dc, s, x, y, [rgb(255, 255, 255), rgb(0, 57, 166), rgb(213, 43, 30)]),
        Lang::Pt => {
            // Brazil: a green field, the yellow lozenge as a disc, the
            // blue globe inside it.
            let base = RECT {
                left: px(s, x),
                top: px(s, y),
                right: px(s, x) + w,
                bottom: px(s, y) + h,
            };
            fill(dc, &base, rgb(0, 156, 59));
            disc(dc, px(s, x) + w / 2, px(s, y) + h / 2, (h * 5 / 12).max(2), rgb(255, 223, 0));
            disc(dc, px(s, x) + w / 2, px(s, y) + h / 2, (h / 5).max(1), rgb(0, 39, 118));
        }
        Lang::Ar => {
            // No single country speaks for Arabic: a green field and a
            // white bar.
            let base = RECT {
                left: px(s, x),
                top: px(s, y),
                right: px(s, x) + w,
                bottom: px(s, y) + h,
            };
            fill(dc, &base, rgb(0, 108, 53));
            let bar = RECT {
                left: px(s, x) + w / 5,
                top: px(s, y) + h * 7 / 12,
                right: px(s, x) + w * 4 / 5,
                bottom: px(s, y) + h * 9 / 12,
            };
            fill(dc, &bar, rgb(255, 255, 255));
        }
    }
}

/// A flag of three horizontal stripes.
unsafe fn stripes(dc: HDC, s: f32, x: i32, y: i32, colors: [COLORREF; 3]) {
    let (w, h) = (px(s, 18), px(s, 12));
    for (i, color) in colors.into_iter().enumerate() {
        let rect = RECT {
            left: px(s, x),
            top: px(s, y) + h * i as i32 / 3,
            right: px(s, x) + w,
            bottom: px(s, y) + h * (i as i32 + 1) / 3,
        };
        fill(dc, &rect, color);
    }
}

/// A five-pointed star filled through GDI's Polygon — China's canton.
unsafe fn star(dc: HDC, cx: i32, cy: i32, radius: i32, color: COLORREF) {
    let mut points = [windows_sys::Win32::Foundation::POINT { x: 0, y: 0 }; 10];
    for i in 0..10 {
        let angle = -std::f64::consts::FRAC_PI_2 + i as f64 * std::f64::consts::PI / 5.0;
        let r = if i % 2 == 0 {
            radius as f64
        } else {
            radius as f64 * 0.382
        };
        points[i] = windows_sys::Win32::Foundation::POINT {
            x: cx + (r * angle.cos()) as i32,
            y: cy + (r * angle.sin()) as i32,
        };
    }
    let brush = CreateSolidBrush(color);
    let old_brush = SelectObject(dc, brush as HGDIOBJ);
    let null_pen = GetStockObject(NULL_PEN as i32) as HGDIOBJ;
    let old_pen = SelectObject(dc, null_pen);
    gdi::Polygon(dc, points.as_ptr(), 10);
    SelectObject(dc, old_pen);
    SelectObject(dc, old_brush);
    DeleteObject(brush as HGDIOBJ);
}

/// A small filled disc — Taiwan's sun at flag size.
unsafe fn disc(dc: HDC, cx: i32, cy: i32, radius: i32, color: COLORREF) {
    let brush = CreateSolidBrush(color);
    let old_brush = SelectObject(dc, brush as HGDIOBJ);
    let null_pen = GetStockObject(NULL_PEN as i32) as HGDIOBJ;
    let old_pen = SelectObject(dc, null_pen);
    gdi::Ellipse(
        dc,
        cx - radius,
        cy - radius,
        cx + radius + 1,
        cy + radius + 1,
    );
    SelectObject(dc, old_pen);
    SelectObject(dc, old_brush);
    DeleteObject(brush as HGDIOBJ);
}

/// A tone's text color — `neutral` is the caller's resting shade.
fn tone_color(tone: &Tone, neutral: COLORREF) -> COLORREF {
    match tone {
        Tone::Ok => GREEN,
        Tone::Err => RED,
        Tone::Neutral => neutral,
    }
}

/// Uppercase for the spaced-caps labels — Turkish keeps its own case,
/// since a plain `to_uppercase` would turn the dotted i into a dotless one.
fn caps(value: &str) -> String {
    if matches!(lang::current(), Lang::Tr) {
        value.to_string()
    } else {
        value.to_uppercase()
    }
}

/// A logical rectangle in device pixels.
fn area(s: f32, x: i32, y: i32, w: i32, h: i32) -> RECT {
    RECT { left: px(s, x), top: px(s, y), right: px(s, x + w), bottom: px(s, y + h) }
}

/// A gradient from top to bottom, one line at a time: no banding.
unsafe fn gradient(dc: HDC, rect: &RECT, from: COLORREF, to: COLORREF) {
    let len = (rect.bottom - rect.top).max(1) as f32;
    for y in rect.top..rect.bottom {
        let strip = RECT { top: y, bottom: y + 1, ..*rect };
        fill(dc, &strip, blend(from, to, (y - rect.top) as f32 / len));
    }
}

unsafe fn fill(dc: HDC, rect: &RECT, color: COLORREF) {
    let brush = CreateSolidBrush(color);
    FillRect(dc, rect, brush);
    DeleteObject(brush as HGDIOBJ);
}

#[derive(Clone, Copy, PartialEq)]
enum Align {
    Left,
    Center,
    Right,
}

/// `size` is the letters' own height, not the line's. Every font is made
/// once and kept: a page asks for the same few dozens of times.
unsafe fn font(size: i32, weight: i32) -> HGDIOBJ {
    thread_local!(static MADE: std::cell::RefCell<HashMap<(i32, i32), HGDIOBJ>> = Default::default());
    MADE.with_borrow_mut(|made| *made.entry((size, weight)).or_insert_with(|| unsafe { make_font(size, weight) }))
}

unsafe fn make_font(size: i32, weight: i32) -> HGDIOBJ {
    gdi::CreateFontW(
        -size,
        0,
        0,
        0,
        weight,
        0,
        0,
        0,
        DEFAULT_CHARSET as u32,
        0,
        0,
        5,
        0,
        wide("Segoe UI").as_ptr(),
    ) as HGDIOBJ
}

/// Whether a line holds Arabic letters.
fn is_arabic(value: &str) -> bool {
    value.chars().any(|c| ('\u{600}'..='\u{6ff}').contains(&c))
}

/// Letter spacing pulls joined Arabic letters apart: none for those lines.
fn tracking(value: &str, track: i32) -> i32 {
    if is_arabic(value) { 0 } else { track }
}

/// Width in device pixels of a string at a size, weight and tracking.
unsafe fn measure(dc: HDC, value: &str, size: i32, weight: i32, track: i32) -> i32 {
    let font = font(size, weight);
    let old = SelectObject(dc, font);
    gdi::SetTextCharacterExtra(dc, tracking(value, track));
    let w = wide(value);
    let mut extent: windows_sys::Win32::Foundation::SIZE = std::mem::zeroed();
    gdi::GetTextExtentPoint32W(dc, w.as_ptr(), w.len() as i32 - 1, &mut extent);
    gdi::SetTextCharacterExtra(dc, 0);
    SelectObject(dc, old);
    extent.cx
}

/// One line at a logical anchor (its left edge, center or right edge), in
/// at most `room`: too long for it (some languages are), it is written
/// smaller, and only past the smallest readable size is it cut.
#[allow(clippy::too_many_arguments)]
unsafe fn put(
    dc: HDC,
    s: f32,
    x: i32,
    y: i32,
    room: i32,
    value: &str,
    size: i32,
    weight: i32,
    track: i32,
    align: Align,
    color: COLORREF,
) {
    if value.is_empty() {
        return;
    }
    let (room, track) = (px(s, room), px(s, track));
    let mut fitted = size;
    while fitted > 11 && measure(dc, value, px(s, fitted), weight, track) > room {
        fitted -= 1;
    }
    // A smaller line keeps the middle of the one planned.
    let y = px(s, y) + px(s, size - fitted) * 2 / 3;
    let size = px(s, fitted);
    let mut value = std::borrow::Cow::Borrowed(value);
    if measure(dc, &value, size, weight, track) > room {
        let mut kept: Vec<char> = value.chars().collect();
        while kept.pop().is_some() {
            let cut = kept.iter().collect::<String>() + "\u{2026}";
            if measure(dc, &cut, size, weight, track) <= room {
                value = cut.into();
                break;
            }
        }
    }
    let track = tracking(&value, track);
    // The tracking trails the last letter too — taken off so a centered
    // label is truly centered.
    let w = measure(dc, &value, size, weight, track) - track;
    let left = match align {
        Align::Left => px(s, x),
        Align::Center => px(s, x) - w / 2,
        Align::Right => px(s, x) - w,
    };
    let font = font(size, weight);
    let old = SelectObject(dc, font);
    gdi::SetTextCharacterExtra(dc, track);
    SetTextColor(dc, color);
    let arabic = is_arabic(&value);
    if arabic {
        gdi::SetTextAlign(dc, gdi::TA_RTLREADING);
    }
    let text = wide(&value);
    TextOutW(dc, left, y, text.as_ptr(), text.len() as i32 - 1);
    if arabic {
        gdi::SetTextAlign(dc, 0);
    }
    gdi::SetTextCharacterExtra(dc, 0);
    SelectObject(dc, old);
}

/// A text wrapped in a logical rectangle, written smaller until it fits.
unsafe fn paragraph(dc: HDC, s: f32, place: RECT, value: &str, size: i32, weight: i32, color: COLORREF) {
    if value.is_empty() {
        return;
    }
    let place = area(s, place.left, place.top, place.right - place.left, place.bottom - place.top);
    let mut text = wide(value);
    let len = text.len() as i32 - 1;
    let mut flags = gdi::DT_WORDBREAK | gdi::DT_NOPREFIX | gdi::DT_EDITCONTROL;
    let arabic = is_arabic(value);
    if arabic {
        flags |= gdi::DT_RTLREADING | gdi::DT_RIGHT;
    }
    SetTextColor(dc, color);
    let mut size = size;
    loop {
        let font = font(px(s, size), weight);
        let old = SelectObject(dc, font);
        let mut need = RECT { bottom: place.top, ..place };
        gdi::DrawTextW(dc, text.as_mut_ptr(), len, &mut need, flags | gdi::DT_CALCRECT);
        let fits = need.bottom <= place.bottom && need.right <= place.right;
        if fits || size <= 11 {
            let mut place = place;
            // The block stays beside its title; its lines start from its
            // own right edge.
            if arabic {
                place.right = place.right.min(place.left + need.right - need.left);
            }
            gdi::DrawTextW(dc, text.as_mut_ptr(), len, &mut place, flags | gdi::DT_END_ELLIPSIS);
        }
        SelectObject(dc, old);
        if fits || size <= 11 {
            return;
        }
        size -= 1;
    }
}

/// How a button presents itself.
#[derive(Clone, Copy, PartialEq)]
enum Look {
    /// The sunset gradient: what the page is for.
    Main,
    Quiet,
    /// Nothing left to press.
    Off,
}

/// An action button at `(x, y, w, h)`.
#[allow(clippy::too_many_arguments)]
unsafe fn button(
    dc: HDC,
    s: f32,
    (x, y, w, h): (i32, i32, i32, i32),
    label: &str,
    size: i32,
    look: Look,
    fade: f32,
) {
    let rect = area(s, x, y, w, h);
    let radius = px(s, 14);
    {
        let c = Canvas::new(dc);
        match look {
            Look::Main => {
                // The halo, brighter under the cursor.
                for (grow, veil) in [(5, 0.10), (2, 0.16)] {
                    let halo = area(s, x - grow, y - grow, w + grow * 2, h + grow * 2);
                    c.round(&halo, radius + px(s, grow), Fill::Veil(PINK, veil * (0.6 + fade)));
                }
                let lit = |color| blend(color, WHITE, 0.16 * fade);
                c.round(&rect, radius, Fill::Across(lit(PINK), lit(ORANGE)));
            }
            Look::Quiet => {
                c.round(&rect, radius, Fill::Flat(blend(BTN_IDLE, WHITE, 0.10 * fade)));
                c.outline(&rect, radius, blend(PANEL_EDGE, PINK, 0.35 + 0.5 * fade), s);
            }
            Look::Off => c.round(&rect, radius, Fill::Flat(BTN_IDLE)),
        }
    }
    let color = if look == Look::Off { MUTED } else { WHITE };
    let top = y + (h - size * 4 / 3) / 2;
    put(dc, s, x + w / 2, top, w - 24, &caps(label), size, BOLD, 1, Align::Center, color);
}

/// The window's scale: a little under the screen's own (its DPI) or a
/// share of its width, whichever is larger, and never more than about
/// four fifths of the room above the taskbar.
fn screen_scale() -> f32 {
    unsafe {
        let screen = gdi::GetDC(null_mut());
        let dpi = gdi::GetDeviceCaps(screen, gdi::LOGPIXELSX as i32);
        gdi::ReleaseDC(null_mut(), screen);
        let mut work: RECT = std::mem::zeroed();
        if SystemParametersInfoW(SPI_GETWORKAREA, 0, (&raw mut work).cast(), 0) == 0 {
            work = RECT {
                left: 0,
                top: 0,
                right: GetSystemMetrics(SM_CXSCREEN),
                bottom: GetSystemMetrics(SM_CYSCREEN),
            };
        }
        fit_scale(dpi, work.right - work.left, work.bottom - work.top - GetSystemMetrics(SM_CYCAPTION) * 2)
    }
}

fn fit_scale(dpi: i32, width: i32, height: i32) -> f32 {
    let wanted = (dpi as f32 / 96.0 * 0.85).max(width as f32 / 2000.0);
    let fits = (width as f32 / W as f32).min(height as f32 / H as f32) * 0.82;
    wanted.min(fits).max(0.6)
}

fn px(scale: f32, value: i32) -> i32 {
    (value as f32 * scale).round() as i32
}

/// A program's own icon, for the list; null when it cannot be read.
unsafe fn exe_icon(pid: u32) -> HICON {
    use windows_sys::Win32::System::Threading::{PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW};
    let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, FALSE, pid);
    if process.is_null() {
        return null_mut();
    }
    let mut path = [0u16; 1024];
    // One short of the buffer: the path stays NUL-ended.
    let mut len = path.len() as u32 - 1;
    let found = QueryFullProcessImageNameW(process, 0, path.as_mut_ptr(), &mut len) != 0;
    CloseHandle(process);
    let mut icon: HICON = null_mut();
    if found {
        windows_sys::Win32::UI::Shell::ExtractIconExW(path.as_ptr(), 0, &mut icon, null_mut(), 1);
    }
    icon
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_always_fits_the_screen() {
        // 1366x768, 1080p at 100, 125 and 150 %, 1440p, 4K at 150 %.
        for (dpi, w, h) in
            [(96, 1366, 728), (96, 1920, 1040), (120, 1920, 1030), (144, 1920, 1020), (96, 2560, 1400), (144, 3840, 2088)]
        {
            let height = h - 60;
            let s = fit_scale(dpi, w, height);
            assert!(px(s, W) <= w && px(s, H) <= height, "{dpi} {w}x{h}: {s}");
            assert!(s > 0.75, "{dpi} {w}x{h}: {s}");
        }
    }

    #[test]
    fn the_animations_last_the_same_at_any_frame_rate() {
        let left = |frames: i32, each: f32| (0..frames).fold(1.0, |left, _| left * (1.0 - ease_step(each)));
        assert!((left(10, 0.016) - left(5, 0.032)).abs() < 0.001);
        assert!(left(10, 0.016) < 0.02);
    }

    #[test]
    fn the_injector_is_not_in_its_own_list() {
        let list = list_programs(&HashMap::new());
        assert!(list.shown.iter().all(|p| p.pid != std::process::id()));
    }

    #[test]
    fn the_steps_are_joined_by_number() {
        let text = steps(&["1.  one", "     more", "2.  two"]);
        assert_eq!(text.replace("onemore", "one more"), "1.  one more\n2.  two");
    }

    #[test]
    fn the_downloads_buttons_answer_where_they_are_drawn() {
        for pack in downloads::PACKS {
            let y = TOP + CARD_STEP * pack as i32 + DLBTN_DY;
            assert_eq!(pack_at(DLBTN_X + 5, y + 5), Some(pack));
            assert_eq!(pack_at(DLBTN_X - 5, y + 5), None);
        }
        let (x, y, w, h) = SAVES_BTN;
        assert!(on_saves(x + 5, y + 5) && !on_saves(x - 5, y + 5));
        assert_eq!(pack_at(x + w / 2, y + h / 2), None);
        // Whole in the window.
        const { assert!(SAVES_Y + SAVES_H < H) };
    }

    #[test]
    fn the_mods_buttons_answer_where_they_are_drawn() {
        for m in MODS {
            let base = TOP + MOD_STEP * m as i32 + MOD_BTN_DY;
            // Scroll the card into the band, then hit its button where it lands.
            let scroll = (base - 300).clamp(0, mods_max_scroll());
            let y = base - scroll;
            assert!(mod_hit(scroll, DLBTN_X + 5, y + 5) == Some(m), "{}", m.repo());
            assert!(mod_hit(scroll, DLBTN_X - 5, y + 5).is_none());
            assert!(m.page().ends_with("/releases") && m.repo().matches('/').count() == 1);
        }
        assert!(TABS.last() == Some(&Tab::Mods));
        // Four cards do not fit: the band scrolls.
        const { assert!(mods_max_scroll() > 0) };
        const { assert!(FADE_MODS + MODS.len() == 13) };
        // The sidebar's bars stay under the last page's name.
        const { assert!(NAV_Y + NAV_STEP * TABS.len() as i32 <= MINI_Y) };
    }
}
