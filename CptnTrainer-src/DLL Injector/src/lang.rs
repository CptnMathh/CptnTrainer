// CptnTrainer - a standalone in-game trainer
// Copyright (C) 2025-2026 CptnMath
//
// License: GNU Affero General Public License v3 with additional terms
// (attribution is mandatory in any reuse, including AI-generated output).
// See the LICENSE file at the repository root. This notice must not be
// removed.

//! The launcher's languages — the same ten the trainer's menu speaks:
//! English, French, Spanish, Turkish, Simplified and Traditional
//! Chinese, German, Portuguese, Russian and Arabic, with the same settings keys so a pick feels familiar
//! everywhere. English unless the user picks otherwise.

use std::sync::atomic::{AtomicUsize, Ordering};

use crate::log_path;

/// The languages the launcher speaks, in the dropdown's order — the
/// trainer menu's order, so the two never disagree.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En = 0,
    Fr = 1,
    Es = 2,
    Tr = 3,
    Zh = 4,
    ZhHant = 5,
    De = 6,
    Pt = 7,
    Ru = 8,
    Ar = 9,
}

/// The languages' count — the dropdown's rows.
pub const COUNT: usize = 10;

/// Each language's name in its own tongue, in the dropdown's order.
pub const NAMES: [&str; COUNT] =
    [
        "English", "Français", "Español", "Türkçe", "简体中文", "繁體中文", "Deutsch", "Português",
        "Русский", "العربية",
    ];

/// The persistence keys — the trainer menu's own, so the two files
/// could even be merged one day without a migration.
const KEYS: [&str; COUNT] = ["en", "fr", "es", "tr", "zh", "zh-tw", "de", "pt", "ru", "ar"];

static LANG: AtomicUsize = AtomicUsize::new(usize::MAX);

/// The language file sits beside the install note and the log.
fn lang_path() -> std::path::PathBuf {
    log_path()
        .parent()
        .map(|dir| dir.join("injector-lang.txt"))
        .unwrap_or_else(|| std::path::PathBuf::from("injector-lang.txt"))
}

/// The index's language.
pub fn at(index: usize) -> Lang {
    match index {
        1 => Lang::Fr,
        2 => Lang::Es,
        3 => Lang::Tr,
        4 => Lang::Zh,
        5 => Lang::ZhHant,
        6 => Lang::De,
        7 => Lang::Pt,
        8 => Lang::Ru,
        9 => Lang::Ar,
        _ => Lang::En,
    }
}

/// The picked language's index: the file's word wins; without one,
/// Windows' own UI language decides.
pub fn index() -> usize {
    let cached = LANG.load(Ordering::Relaxed);
    if cached != usize::MAX {
        return cached;
    }
    // English unless the user picked otherwise — the file is the only vote.
    let index = std::fs::read_to_string(lang_path())
        .ok()
        .and_then(|v| KEYS.iter().position(|&k| k == v.trim()))
        .unwrap_or(0);
    LANG.store(index, Ordering::Relaxed);
    index
}

/// The current language.
pub fn current() -> Lang {
    at(index())
}

/// Picks the language by its dropdown row and remembers it.
pub fn set_index(i: usize) {
    let i = i.min(COUNT - 1);
    LANG.store(i, Ordering::Relaxed);
    let path = lang_path();
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(path, KEYS[i]);
}

/// Every translatable string the window shows, one struct per language
/// so a missing translation fails to compile instead of falling back.
/// `{c}` and `{e}` in a `_fmt` string are placeholders replaced at use.
pub struct Tr {
    // Tabs and header.
    pub tab_inject: &'static str,
    pub tab_install: &'static str,
    pub tagline: &'static str,
    // The Injection page.
    pub inject_explainer: &'static str,
    pub no_processes: &'static str,
    pub inject_btn: &'static str,
    pub injecting_btn: &'static str,
    pub injected_btn: &'static str,
    pub inject_hint: &'static str,
    pub inject_failed_fmt: &'static str,
    pub injecting_fmt: &'static str,
    pub injected_into_fmt: &'static str,
    pub already_injected_fmt: &'static str,
    pub already_loaded_fmt: &'static str,
    pub select_first: &'static str,
    pub no_process_status: &'static str,
    pub process_count_fmt: &'static str,
    // The Installation page.
    pub install_how_title: &'static str,
    pub install_how: [&'static str; 4],
    pub install_do_title: &'static str,
    pub install_steps: [&'static str; 4],
    pub install_note: [&'static str; 2],
    pub install_status_title: &'static str,
    pub install_not_installed: &'static str,
    pub installed_status: &'static str,
    pub missing_status: &'static str,
    pub place_again: &'static str,
    pub loaders_fmt: &'static str,
    pub no_loaders: &'static str,
    pub install_btn: &'static str,
    pub uninstall_btn: &'static str,
    pub update_install_btn: &'static str,
    pub outdated_status: &'static str,
    pub close_game: &'static str,
    // The outcomes shared with main.rs.
    pub installed_fmt: &'static str,
    pub installed_warn: &'static str,
    pub removed_ok: &'static str,
    pub removed_none: &'static str,
    pub nothing_installed: &'static str,
    pub no_runner_exe: &'static str,
    pub pick_folder_title: &'static str,
    pub confirm_inject_fmt: &'static str,
    pub confirm_inject_title: &'static str,
    /// Access denied: offer to restart as Administrator.
    pub elevate_ask: &'static str,
}

/// English — the fallback every other language is measured against.
pub const EN: Tr = Tr {
    tab_inject: "Injection",
    tab_install: "Installation",
    tagline: "trainer launcher",
    inject_explainer: "Pick the title's process — the trainer rides inside it.",
    no_processes: "No window detected yet.",
    inject_btn: "INJECT",
    injecting_btn: "INJECTING…",
    injected_btn: "INJECTED ✓",
    inject_hint: "↑ ↓ select · Enter or click Inject",
    inject_failed_fmt: "Injection into {c} failed: {e}",
    injecting_fmt: "Injecting into {c}…",
    injected_into_fmt: "Injected into {c} — everything is in place; you can close this window.",
    already_injected_fmt:
        "Already injected into {c} — close this window, or restart it for another round.",
    already_loaded_fmt:
        "CptnTrainer.dll is already loaded in {c}. Restart the game before re-injecting.",
    select_first: "Select an application from the list first.",
    no_process_status: "No process detected · searching again in 5 s",
    process_count_fmt: "{c} processes · auto-refresh: 5 s",
    install_how_title: "HOW IT WORKS",
    install_how: [
        "CptnTrainer.dll is copied into the runner's mods folder, beside its exe.",
        "Port runners of the LarpCity family (vodka, CNF, forks…) natively load",
        "every dll in that folder before the game starts — the trainer simply",
        "rides along, whichever port you use. Nothing of the game is modified.",
    ],
    install_do_title: "WHAT YOU DO",
    install_steps: [
        "1.  Press Install and pick the runner's folder — the one holding",
        "     vodka.exe, larp.exe, or tequila.exe — NOT the game's own folder.",
        "2.  Launch the game as usual — the trainer comes up by itself.",
        "3.  Uninstall deletes the copied file — nothing else is touched.",
    ],
    install_note: [
        "Tested on vodka and LarpCity ports, if it's no working for you",
        " on other ports, use the classic way instead — Injection always works.",
    ],
    install_status_title: "STATUS",
    install_not_installed: "Not installed — press Install to set it up.",
    installed_status: "Installed — the trainer loads with every launch.",
    missing_status: "Folder remembered, but the files are missing:",
    place_again: "Press Install to place them again.",
    loaders_fmt: "Mods loaders detected there: {c}",
    no_loaders: "No runner here advertises mods support — it may not load.",
    install_btn: "INSTALL",
    uninstall_btn: "UNINSTALL",
    update_install_btn: "UPDATE INSTALL",
    outdated_status: "A new version is ready: press UPDATE (game closed).",
    close_game: "Some files are still in use: close the game and the runner, then press UNINSTALL again.",
    installed_fmt: "Installed — {c} will load it at start",
    installed_warn: "Installed — but no runner here advertises mods support, it may not load",
    removed_ok: "Removed CptnTrainer.dll from the mods folder",
    removed_none: "Nothing to remove there — forgotten",
    nothing_installed: "nothing is installed",
    no_runner_exe: "no runner exe in that folder",
    pick_folder_title: "Pick the runner's folder — the one holding vodka.exe / larp.exe / tequila.exe",
    confirm_inject_fmt: "{c} is not a known game port — inject the trainer into it anyway?",
    confirm_inject_title: "Unrecognized target",
    elevate_ask: "Windows denied access to the game. It may be running as Administrator.\n\nRestart CptnTrainer as Administrator now?",
};

/// Français — même couverture, mot pour mot à sa place.
pub const FR: Tr = Tr {
    tab_inject: "Injection",
    tab_install: "Installation",
    tagline: "lanceur du trainer",
    inject_explainer: "Choisis le processus du titre — le trainer embarque dedans.",
    no_processes: "Aucune fenêtre détectée pour l'instant.",
    inject_btn: "INJECTER",
    injecting_btn: "INJECTION…",
    injected_btn: "INJECTÉ ✓",
    inject_hint: "↑ ↓ choisir · Entrée ou clic Injecter",
    inject_failed_fmt: "Injection dans {c} échouée : {e}",
    injecting_fmt: "Injection dans {c}…",
    injected_into_fmt: "Injecté dans {c} — tout est en place ; tu peux fermer cette fenêtre.",
    already_injected_fmt:
        "Déjà injecté dans {c} — ferme cette fenêtre, ou relance-la pour une autre passe.",
    already_loaded_fmt:
        "CptnTrainer.dll est déjà chargée dans {c}. Relance le jeu avant de réinjecter.",
    select_first: "Choisis d'abord une application dans la liste.",
    no_process_status: "Aucun processus détecté · nouvelle recherche dans 5 s",
    process_count_fmt: "{c} processus · rafraîchissement : 5 s",
    install_how_title: "COMMENT ÇA MARCHE",
    install_how: [
        "CptnTrainer.dll est copiée dans le dossier mods du runner, à côté de son exe.",
        "Les ports de la famille LarpCity (vodka, CNF, forks…) chargent nativement",
        "chaque dll de ce dossier avant le démarrage du jeu — le trainer est",
        "simplement du voyage, quel que soit le port. Le jeu n'est pas modifié.",
    ],
    install_do_title: "CE QUE TU FAIS",
    install_steps: [
        "1.  Appuie sur Install et choisis le dossier du runner — celui qui",
        "     contient vodka.exe, larp.exe ou tequila.exe — PAS le dossier du jeu.",
        "2.  Lance le jeu comme d'habitude — le trainer arrive tout seul.",
        "3.  Uninstall supprime le fichier copié — rien d'autre n'est touché.",
    ],
    install_note: [
        "Testé sur vodka et les ports de la famille LarpCity — mais les ports diffèrent :",
        "si le tien ne le charge pas, utilise l'ancienne technique — Injection marche toujours.",
    ],
    install_status_title: "ÉTAT",
    install_not_installed: "Non installé — appuie sur Install pour le mettre en place.",
    installed_status: "Installé — le trainer se charge à chaque lancement.",
    missing_status: "Dossier mémorisé, mais les fichiers manquent :",
    place_again: "Appuie sur Install pour les replacer.",
    loaders_fmt: "Chargeurs de mods détectés là-bas : {c}",
    no_loaders: "Aucun runner ici n'annonce le support des mods — ça peut ne pas charger.",
    install_btn: "INSTALL",
    uninstall_btn: "UNINSTALL",
    update_install_btn: "METTRE À JOUR",
    outdated_status: "Nouvelle version disponible : METTRE À JOUR (jeu fermé).",
    close_game: "Des fichiers sont encore utilisés : ferme le jeu et le runner, puis refais UNINSTALL.",
    installed_fmt: "Installé — chargé au démarrage par {c}",
    installed_warn:
        "Installé — mais aucun runner ici n'annonce le support des mods, ça peut ne pas charger",
    removed_ok: "CptnTrainer.dll retirée du dossier mods",
    removed_none: "Rien à retirer là-bas — oublié",
    nothing_installed: "rien n'est installé",
    no_runner_exe: "aucun exe de runner dans ce dossier",
    pick_folder_title: "Choisis le dossier du runner — celui qui contient vodka.exe / larp.exe / tequila.exe",
    confirm_inject_fmt: "{c} n'est pas un port de jeu connu — injecter le trainer quand même ?",
    confirm_inject_title: "Cible non reconnue",
    elevate_ask: "Windows a refusé l'accès au jeu. Il tourne peut-être en Administrateur.\n\nRedémarrer CptnTrainer en Administrateur maintenant ?",
};

/// Türkçe — aynı kapsam, yerli yerinde. Düğmeler de Türkçe: KUR / KALDIR.
pub const TR_TR: Tr = Tr {
    tab_inject: "Enjeksiyon",
    tab_install: "Kurulum",
    tagline: "trainer başlatıcısı",
    inject_explainer: "Oyunun işlemini seç — trainer onun içine yerleşir.",
    no_processes: "Henüz pencere algılanmadı.",
    inject_btn: "ENJEKTE ET",
    injecting_btn: "ENJEKTE EDİLİYOR…",
    injected_btn: "ENJEKTE EDİLDİ ✓",
    inject_hint: "↑ ↓ seç · Enter ya da tıkla Enjekte Et",
    inject_failed_fmt: "{c} içine enjeksiyon başarısız: {e}",
    injecting_fmt: "{c} içine enjekte ediliyor…",
    injected_into_fmt: "{c} içine enjekte edildi — her şey yerinde; bu pencereyi kapatabilirsin.",
    already_injected_fmt:
        "{c} içine zaten enjekte edildi — bu pencereyi kapat ya da yeni bir tur için yeniden başlat.",
    already_loaded_fmt:
        "CptnTrainer.dll zaten {c} içinde yüklü. Yeniden enjekte etmeden önce oyunu yeniden başlat.",
    select_first: "Önce listeden bir uygulama seç.",
    no_process_status: "İşlem algılanmadı · 5 sn içinde yeniden aranıyor",
    process_count_fmt: "{c} işlem · otomatik yenileme: 5 sn",
    install_how_title: "NASIL ÇALIŞIR",
    install_how: [
        "CptnTrainer.dll, runner'ın mods klasörüne, exe'sinin yanına kopyalanır.",
        "LarpCity ailesinin port runner'ları (vodka, CNF, fork'lar…) o klasördeki",
        "her dll'i oyun başlamadan önce kendiliğinden yükler — trainer da hangi",
        "portu kullanırsan kullan onlarla birlikte gelir. Oyunda hiçbir şey değiştirilmez.",
    ],
    install_do_title: "YAPMAN GEREKENLER",
    install_steps: [
        "1.  KUR'a bas ve runner'ın klasörünü seç — vodka.exe, larp.exe ya da tequila.exe",
        "     dosyasını içeren klasörü — oyunun kendi klasörünü DEĞİL.",
        "2.  Oyunu her zamanki gibi başlat — trainer kendiliğinden gelir.",
        "3.  KALDIR kopyalanan dosyayı siler — başka hiçbir şeye dokunulmaz.",
    ],
    install_note: [
        "vodka ve LarpCity ailesi portlarında test edildi — ama portlar farklıdır:",
        "seninki yüklemezse klasik yolu kullan — Enjeksiyon her zaman çalışır.",
    ],
    install_status_title: "DURUM",
    install_not_installed: "Kurulu değil — kurmak için KUR'a bas.",
    installed_status: "Kurulu — trainer her açılışta yüklenir.",
    missing_status: "Klasör hatırlanıyor ama dosyalar eksik:",
    place_again: "Yeniden yerleştirmek için KUR'a bas.",
    loaders_fmt: "Orada algılanan mods yükleyicileri: {c}",
    no_loaders: "Buradaki hiçbir runner mods desteğini bildirmiyor — yüklenmeyebilir.",
    install_btn: "KUR",
    uninstall_btn: "KALDIR",
    update_install_btn: "GÜNCELLE",
    outdated_status: "Yeni sürüm hazır: GÜNCELLE'ye bas (oyun kapalı).",
    close_game: "Bazı dosyalar hâlâ kullanımda: oyunu ve runner'ı kapatıp KALDIR'a tekrar bas.",
    installed_fmt: "Kuruldu — {c} açılışta yükleyecek",
    installed_warn:
        "Kuruldu — ama buradaki hiçbir runner mods desteğini bildirmiyor, yüklenmeyebilir",
    removed_ok: "CptnTrainer.dll mods klasöründen kaldırıldı",
    removed_none: "Orada kaldırılacak bir şey yok — unutuldu",
    nothing_installed: "hiçbir şey kurulu değil",
    no_runner_exe: "o klasörde runner exe'si yok",
    pick_folder_title: "Runner'ın klasörünü seç — vodka.exe / larp.exe / tequila.exe dosyasını içeren klasörü",
    confirm_inject_fmt: "{c} bilinen bir oyun portu değil — trainer yine de enjekte edilsin mi?",
    confirm_inject_title: "Tanınmayan hedef",
    elevate_ask: "Windows oyuna erişimi reddetti. Oyun yönetici olarak çalışıyor olabilir.\n\nCptnTrainer şimdi yönetici olarak yeniden başlatılsın mı?",
};

/// Español — la misma cobertura, en su lugar.
pub const ES: Tr = Tr {
    tab_inject: "Inyección",
    tab_install: "Instalación",
    tagline: "lanzador del trainer",
    inject_explainer: "Elige el proceso del juego — el trainer viaja dentro.",
    no_processes: "Ninguna ventana detectada por ahora.",
    inject_btn: "INYECTAR",
    injecting_btn: "INYECTANDO…",
    injected_btn: "INYECTADO ✓",
    inject_hint: "↑ ↓ elegir · Intro o clic en Inyectar",
    inject_failed_fmt: "La inyección en {c} falló: {e}",
    injecting_fmt: "Inyectando en {c}…",
    injected_into_fmt: "Inyectado en {c} — todo está en su sitio; puedes cerrar esta ventana.",
    already_injected_fmt:
        "Ya inyectado en {c} — cierra esta ventana, o reiníciala para otra ronda.",
    already_loaded_fmt:
        "CptnTrainer.dll ya está cargada en {c}. Reinicia el juego antes de reinyectar.",
    select_first: "Elige primero una aplicación de la lista.",
    no_process_status: "Ningún proceso detectado · nueva búsqueda en 5 s",
    process_count_fmt: "{c} procesos · actualización: 5 s",
    install_how_title: "CÓMO FUNCIONA",
    install_how: [
        "CptnTrainer.dll se copia en la carpeta mods del runner, junto a su exe.",
        "Los ports de la familia LarpCity (vodka, CNF, forks…) cargan de forma",
        "nativa cada dll de esa carpeta antes de que arranque el juego — el",
        "trainer simplemente viaja con ellos. Nada del juego se modifica.",
    ],
    install_do_title: "LO QUE HACES",
    install_steps: [
        "1.  Pulsa Install y elige la carpeta del runner — la que contiene",
        "     vodka.exe, larp.exe o tequila.exe — NO la carpeta del juego.",
        "2.  Inicia el juego como siempre — el trainer aparece solo.",
        "3.  Uninstall borra el archivo copiado — nada más se toca.",
    ],
    install_note: [
        "Probado en vodka y ports de la familia LarpCity — pero los ports difieren:",
        "si el tuyo no lo carga, usa el método clásico — Inyección siempre funciona.",
    ],
    install_status_title: "ESTADO",
    install_not_installed: "No instalado — pulsa Install para configurarlo.",
    installed_status: "Instalado — el trainer se carga con cada inicio.",
    missing_status: "Carpeta recordada, pero faltan los archivos:",
    place_again: "Pulsa Install para colocarlos de nuevo.",
    loaders_fmt: "Cargadores de mods detectados allí: {c}",
    no_loaders: "Ningún runner aquí anuncia soporte de mods — puede no cargarse.",
    install_btn: "INSTALL",
    uninstall_btn: "UNINSTALL",
    update_install_btn: "ACTUALIZAR",
    outdated_status: "Hay una versión nueva: pulsa ACTUALIZAR (juego cerrado).",
    close_game: "Algunos archivos siguen en uso: cierra el juego y el runner y pulsa UNINSTALL otra vez.",
    installed_fmt: "Instalado — {c} lo cargará al inicio",
    installed_warn: "Instalado — pero ningún runner aquí anuncia soporte de mods, puede no cargarse",
    removed_ok: "CptnTrainer.dll retirada de la carpeta mods",
    removed_none: "Nada que retirar allí — olvidado",
    nothing_installed: "nada está instalado",
    no_runner_exe: "ningún exe de runner en esa carpeta",
    pick_folder_title: "Elige la carpeta del runner — la que contiene vodka.exe / larp.exe / tequila.exe",
    confirm_inject_fmt: "{c} no es un port de juego conocido — ¿inyectar el trainer de todos modos?",
    confirm_inject_title: "Objetivo no reconocido",
    elevate_ask: "Windows denegó el acceso al juego. Puede que se esté ejecutando como administrador.\n\n¿Reiniciar CptnTrainer como administrador ahora?",
};

/// 简体中文 — 同样的覆盖范围。
pub const ZH: Tr = Tr {
    tab_inject: "注入",
    tab_install: "安装",
    tagline: "修改器启动器",
    inject_explainer: "选择游戏进程进行注入。",
    no_processes: "暂未检测到窗口。",
    inject_btn: "注入",
    injecting_btn: "注入中…",
    injected_btn: "已注入 ✓",
    inject_hint: "↑ ↓ 选择 · 回车或点击注入",
    inject_failed_fmt: "注入 {c} 失败:{e}",
    injecting_fmt: "正在注入 {c}…",
    injected_into_fmt: "已注入到 {c} — 您可以关闭此窗口。",
    already_injected_fmt: "已注入到 {c} — 关闭此窗口,或重新启动以再次注入。",
    already_loaded_fmt: "CptnTrainer.dll 已加载到 {c} 中。重新注入前请重启游戏。",
    select_first: "请先从列表中选择一个应用程序。",
    no_process_status: "未检测到进程 · 5 秒后将重新搜索",
    process_count_fmt: "{c} 个进程 · 自动刷新:5 秒",
    install_how_title: "工作原理",
    install_how: [
        "CptnTrainer.dll 会被复制到游戏启动器的 mods 文件夹,与其 exe 目录并列。",
        "LarpCity 家族的移植版(vodka、CNF、forks…)会在游戏启动前",
        "原生加载该文件夹中的每个 dll — 修改器只是搭个便车，",
        "无论您使用哪个移植版。游戏本身不会被修改。",
    ],
    install_do_title: "您需要做的",
    install_steps: [
        "1.  点击 “安装” 并选择游戏启动器的文件夹 — 即包含",
        "     vodka.exe、larp.exe 或 tequila.exe 的文件夹 — 不是游戏本身的文件夹。",
        "2.  照常启动游戏 — 修改器会自行出现。",
        "3.  “卸载” 只会删除复制的文件 — 不修改任何其他内容。",
    ],
    install_note: [
        "已在 vodka 及 LarpCity 家族移植版上测试 — 但各移植版有差异:",
        "如果您的版本无法加载,请使用手动注入方式 — 注入始终有效。",
    ],
    install_status_title: "状态",
    install_not_installed: "未安装 — 点击 “安装” 进行设置。",
    installed_status: "已安装 — 修改器随每次启动加载。",
    missing_status: "已记录文件夹,但文件缺失:",
    place_again: "点击 Install 重新放置。",
    loaders_fmt: "在该处检测到 mods 加载器:{c}",
    no_loaders: "此处没有游戏启动器声明支持 mods — 可能无法加载。",
    install_btn: "安装",
    uninstall_btn: "卸载",
    update_install_btn: "更新",
    outdated_status: "检测到新版本:请关闭游戏后点击“更新”。",
    close_game: "部分文件仍在使用中：请关闭游戏和游戏启动器，然后再次点击 “卸载”。",
    installed_fmt: "已安装 — 启动时由 {c} 加载",
    installed_warn: "已安装 — 但此处没有游戏启动器声明支持 mods,可能无法加载",
    removed_ok: "已从 mods 文件夹移除 CptnTrainer.dll",
    removed_none: "那里没有可移除的内容",
    nothing_installed: "未安装任何内容",
    no_runner_exe: "该文件夹中没有游戏启动器的 exe",
    pick_folder_title: "选择游戏启动器的文件夹 — 即包含 vodka.exe / larp.exe / tequila.exe 的文件夹",
    confirm_inject_fmt: "{c} 不是已知的游戏移植版 — 仍要注入修改器吗？",
    confirm_inject_title: "未识别的目标",
    elevate_ask: "Windows 拒绝访问游戏。游戏可能正以管理员身份运行。\n\n现在以管理员身份重新启动 CptnTrainer 吗？",
};

/// 繁體中文 — 同樣的覆蓋範圍。
pub const ZH_HANT: Tr = Tr {
    tab_inject: "注入",
    tab_install: "安裝",
    tagline: "修改器啟動器",
    inject_explainer: "選擇遊戲進程 — 修改器將注入其中。",
    no_processes: "暫未偵測到視窗。",
    inject_btn: "注入",
    injecting_btn: "注入中…",
    injected_btn: "已注入 ✓",
    inject_hint: "↑ ↓ 選擇 ·  Enter 或點擊注入",
    inject_failed_fmt: "注入 {c} 失敗:{e}",
    injecting_fmt: "正在注入 {c}…",
    injected_into_fmt: "已注入 {c} — 一切就緒;您可以關閉此視窗。",
    already_injected_fmt: "已注入到 {c} — 關閉此視窗,或重新啟動以再次注入。",
    already_loaded_fmt: "CptnTrainer.dll 已載入到 {c} 中。重新注入前請重啟遊戲。",
    select_first: "請先從清單中選擇一個應用程式。",
    no_process_status: "未偵測到進程 · 5 秒後重新搜尋",
    process_count_fmt: "{c} 個進程 · 自動重新整理:5 秒",
    install_how_title: "運作原理",
    install_how: [
        "CptnTrainer.dll 會被複製到遊戲啟動器的 mods 資料夾,與其 exe 並列。",
        "LarpCity 家族的移植版(vodka、CNF、forks…)會在遊戲啟動前",
        "原生載入該資料夾中的每個 dll — 修改器只是搭個便車，",
        "無論您用哪個移植版。遊戲本身不會被修改。",
    ],
    install_do_title: "您需要做的",
    install_steps: [
        "1.  按下 Install 並選擇遊戲啟動器的資料夾 — 即包含",
        "     vodka.exe、larp.exe 或 tequila.exe 的資料夾 — 不是遊戲本身的資料夾。",
        "2.  照常啟動遊戲 — 修改器會自行出現。",
        "3.  Uninstall 只會刪除複製的檔案 — 不碰任何其他內容。",
    ],
    install_note: [
        "已在 vodka 及 LarpCity 家族移植版上測試 — 但各移植版有差異:",
        "如果您的版本無法載入,請使用經典方式 — 注入始終有效。",
    ],
    install_status_title: "狀態",
    install_not_installed: "未安裝 — 按下 Install 進行設定。",
    installed_status: "已安裝 — 修改器隨每次啟動載入。",
    missing_status: "已記住資料夾,但檔案缺失:",
    place_again: "按下 Install 重新放置。",
    loaders_fmt: "在該處偵測到 mods 載入器:{c}",
    no_loaders: "此處沒有遊戲啟動器聲明支援 mods — 可能無法載入。",
    install_btn: "INSTALL",
    uninstall_btn: "UNINSTALL",
    update_install_btn: "更新",
    outdated_status: "有新版本:請關閉遊戲後點擊「更新」。",
    close_game: "部分檔案仍在使用中：請關閉遊戲和遊戲啟動器，然後再次按下 UNINSTALL。",
    installed_fmt: "已安裝 — 啟動時由 {c} 載入",
    installed_warn: "已安裝 — 但此處沒有遊戲啟動器聲明支援 mods,可能無法載入",
    removed_ok: "已從 mods 資料夾移除 CptnTrainer.dll",
    removed_none: "那裡沒有可移除的內容 — 已遺忘",
    nothing_installed: "未安裝任何內容",
    no_runner_exe: "該資料夾中沒有遊戲啟動器的 exe",
    pick_folder_title: "選擇遊戲啟動器的資料夾 — 即包含 vodka.exe / larp.exe / tequila.exe 的資料夾",
    confirm_inject_fmt: "{c} 不是已知的遊戲移植版 — 仍要注入修改器嗎？",
    confirm_inject_title: "未識別的目標",
    elevate_ask: "Windows 拒絕存取遊戲。遊戲可能正以系統管理員身分執行。\n\n現在要以系統管理員身分重新啟動 CptnTrainer 嗎？",
};

/// Deutsch — dieselbe Abdeckung.
pub const DE: Tr = Tr {
    tab_inject: "Injektion",
    tab_install: "Installation",
    tagline: "Trainer-Starter",
    inject_explainer: "Wähle den Spielprozess — der Trainer läuft darin mit.",
    no_processes: "Noch kein Fenster gefunden.",
    inject_btn: "INJIZIEREN",
    injecting_btn: "INJEKTION…",
    injected_btn: "INJIZIERT ✓",
    inject_hint: "↑ ↓ wählen · Enter/Klick: Injizieren",
    inject_failed_fmt: "Injektion in {c} fehlgeschlagen: {e}",
    injecting_fmt: "Injektion in {c}…",
    injected_into_fmt: "In {c} injiziert — alles ist bereit; du kannst dieses Fenster schließen.",
    already_injected_fmt:
        "Bereits in {c} injiziert — schließe dieses Fenster oder starte es neu.",
    already_loaded_fmt:
        "CptnTrainer.dll ist in {c} schon geladen. Starte das Spiel neu, bevor du erneut injizierst.",
    select_first: "Wähle zuerst eine Anwendung aus der Liste.",
    no_process_status: "Kein Prozess gefunden · neue Suche in 5 s",
    process_count_fmt: "{c} Prozesse · Aktualisierung: 5 s",
    install_how_title: "SO FUNKTIONIERT ES",
    install_how: [
        "CptnTrainer.dll wird in den mods-Ordner des Runners kopiert, neben dessen exe.",
        "Ports der LarpCity-Familie (vodka, CNF, Forks…) laden von sich aus jede",
        "dll in diesem Ordner, bevor das Spiel startet — der Trainer fährt einfach",
        "mit, egal welchen Port du nutzt. Am Spiel wird nichts verändert.",
    ],
    install_do_title: "WAS DU TUST",
    install_steps: [
        "1.  Klicke Install und wähle den Ordner des Runners — den mit",
        "     vodka.exe, larp.exe oder tequila.exe — NICHT den Spielordner.",
        "2.  Starte das Spiel wie gewohnt — der Trainer erscheint von selbst.",
        "3.  Uninstall löscht die kopierte Datei — sonst wird nichts angefasst.",
    ],
    install_note: [
        "Getestet mit vodka- und LarpCity-Ports — falls es bei dir nicht klappt,",
        "nutze den klassischen Weg — die Injektion funktioniert immer.",
    ],
    install_status_title: "STATUS",
    install_not_installed: "Nicht installiert — klicke Install zum Einrichten.",
    installed_status: "Installiert — der Trainer lädt bei jedem Start.",
    missing_status: "Ordner gemerkt, aber die Dateien fehlen:",
    place_again: "Klicke Install, um sie erneut abzulegen.",
    loaders_fmt: "Dort erkannte Mod-Loader: {c}",
    no_loaders: "Kein Runner hier meldet Mod-Unterstützung — es lädt vielleicht nicht.",
    install_btn: "INSTALL",
    uninstall_btn: "UNINSTALL",
    update_install_btn: "AKTUALISIEREN",
    outdated_status: "Neue Version bereit: AKTUALISIEREN (Spiel geschlossen).",
    close_game: "Dateien noch in Benutzung: Spiel und Runner schließen, dann erneut UNINSTALL.",
    installed_fmt: "Installiert — {c} lädt ihn beim Start",
    installed_warn: "Installiert — aber kein Runner hier meldet Mod-Unterstützung",
    removed_ok: "CptnTrainer.dll aus dem mods-Ordner entfernt",
    removed_none: "Dort ist nichts zu entfernen — vergessen",
    nothing_installed: "nichts ist installiert",
    no_runner_exe: "keine Runner-exe in diesem Ordner",
    pick_folder_title: "Wähle den Ordner des Runners — den mit vodka.exe / larp.exe / tequila.exe",
    confirm_inject_fmt: "{c} ist kein bekannter Spiel-Port — den Trainer trotzdem injizieren?",
    confirm_inject_title: "Unbekanntes Ziel",
    elevate_ask: "Windows hat den Zugriff auf das Spiel verweigert. Vielleicht läuft es als Administrator.\n\nCptnTrainer jetzt als Administrator neu starten?",
};

/// Português — a mesma cobertura.
pub const PT: Tr = Tr {
    tab_inject: "Injeção",
    tab_install: "Instalação",
    tagline: "iniciador do trainer",
    inject_explainer: "Escolha o processo do jogo — o trainer roda dentro dele.",
    no_processes: "Nenhuma janela detectada ainda.",
    inject_btn: "INJETAR",
    injecting_btn: "INJETANDO…",
    injected_btn: "INJETADO ✓",
    inject_hint: "↑ ↓ escolher · Enter ou clique em Injetar",
    inject_failed_fmt: "Falha ao injetar em {c}: {e}",
    injecting_fmt: "Injetando em {c}…",
    injected_into_fmt: "Injetado em {c} — tudo pronto; você pode fechar esta janela.",
    already_injected_fmt:
        "Já injetado em {c} — feche esta janela ou abra de novo para outra rodada.",
    already_loaded_fmt:
        "CptnTrainer.dll já está carregada em {c}. Reinicie o jogo antes de injetar de novo.",
    select_first: "Escolha primeiro um aplicativo da lista.",
    no_process_status: "Nenhum processo detectado · nova busca em 5 s",
    process_count_fmt: "{c} processos · atualização: 5 s",
    install_how_title: "COMO FUNCIONA",
    install_how: [
        "A CptnTrainer.dll é copiada para a pasta mods do runner, ao lado do exe.",
        "Os ports da família LarpCity (vodka, CNF, forks…) carregam sozinhos",
        "todas as dlls dessa pasta antes de o jogo iniciar — o trainer apenas",
        "vai junto, qualquer que seja o port. Nada do jogo é modificado.",
    ],
    install_do_title: "O QUE VOCÊ FAZ",
    install_steps: [
        "1.  Aperte Install e escolha a pasta do runner — a que contém",
        "     vodka.exe, larp.exe ou tequila.exe — NÃO a pasta do jogo.",
        "2.  Inicie o jogo como sempre — o trainer aparece sozinho.",
        "3.  Uninstall apaga o arquivo copiado — nada mais é alterado.",
    ],
    install_note: [
        "Testado no vodka e nos ports LarpCity — se não funcionar no seu,",
        "use o jeito clássico — a Injeção sempre funciona.",
    ],
    install_status_title: "SITUAÇÃO",
    install_not_installed: "Não instalado — aperte Install para configurar.",
    installed_status: "Instalado — o trainer carrega em toda inicialização.",
    missing_status: "Pasta lembrada, mas os arquivos sumiram:",
    place_again: "Aperte Install para colocá-los de novo.",
    loaders_fmt: "Carregadores de mods detectados: {c}",
    no_loaders: "Nenhum runner aqui anuncia suporte a mods — pode não carregar.",
    install_btn: "INSTALL",
    uninstall_btn: "UNINSTALL",
    update_install_btn: "ATUALIZAR",
    outdated_status: "Há uma versão nova: aperte ATUALIZAR (jogo fechado).",
    close_game: "Alguns arquivos ainda estão em uso: feche o jogo e o runner e aperte UNINSTALL de novo.",
    installed_fmt: "Instalado — {c} vai carregá-lo ao iniciar",
    installed_warn: "Instalado — mas nenhum runner aqui anuncia suporte a mods",
    removed_ok: "CptnTrainer.dll removida da pasta mods",
    removed_none: "Nada para remover ali — esquecido",
    nothing_installed: "nada está instalado",
    no_runner_exe: "nenhum exe de runner nessa pasta",
    pick_folder_title: "Escolha a pasta do runner — a que contém vodka.exe / larp.exe / tequila.exe",
    confirm_inject_fmt: "{c} não é um port de jogo conhecido — injetar o trainer mesmo assim?",
    confirm_inject_title: "Alvo não reconhecido",
    elevate_ask: "O Windows negou acesso ao jogo. Talvez ele esteja rodando como administrador.\n\nReiniciar o CptnTrainer como administrador agora?",
};

/// Русский — тот же набор строк.
pub const RU: Tr = Tr {
    tab_inject: "Инжект",
    tab_install: "Установка",
    tagline: "запуск трейнера",
    inject_explainer: "Выберите процесс игры — трейнер работает внутри него.",
    no_processes: "Окна пока не найдены.",
    inject_btn: "ИНЖЕКТ",
    injecting_btn: "ИНЖЕКТ…",
    injected_btn: "ГОТОВО ✓",
    inject_hint: "↑ ↓ выбор · Enter или клик по «Инжект»",
    inject_failed_fmt: "Не удалось внедриться в {c}: {e}",
    injecting_fmt: "Внедрение в {c}…",
    injected_into_fmt: "Внедрено в {c} — всё на месте; окно можно закрыть.",
    already_injected_fmt: "Уже внедрено в {c} — закройте окно или перезапустите его.",
    already_loaded_fmt: "CptnTrainer.dll уже загружена в {c}. Перезапустите игру перед повторным инжектом.",
    select_first: "Сначала выберите приложение из списка.",
    no_process_status: "Процесс не найден · повторный поиск через 5 с",
    process_count_fmt: "Процессов: {c} · обновление каждые 5 с",
    install_how_title: "КАК ЭТО РАБОТАЕТ",
    install_how: [
        "CptnTrainer.dll копируется в папку mods раннера, рядом с его exe.",
        "Порты семейства LarpCity (vodka, CNF, форки…) сами загружают каждую",
        "dll из этой папки до запуска игры — трейнер просто подключается вместе",
        "с ними на любом порте. Файлы игры не изменяются.",
    ],
    install_do_title: "ЧТО ДЕЛАТЬ",
    install_steps: [
        "1.  Нажмите Install и выберите папку раннера — ту, где лежит",
        "     vodka.exe, larp.exe или tequila.exe — НЕ папку самой игры.",
        "2.  Запустите игру как обычно — трейнер появится сам.",
        "3.  Uninstall удаляет скопированный файл — больше ничего не трогается.",
    ],
    install_note: [
        "Проверено на vodka и портах LarpCity — если у вас не загружается,",
        "используйте классический способ — инжект работает всегда.",
    ],
    install_status_title: "СОСТОЯНИЕ",
    install_not_installed: "Не установлен — нажмите Install.",
    installed_status: "Установлен — трейнер загружается при каждом запуске.",
    missing_status: "Папка запомнена, но файлов нет:",
    place_again: "Нажмите Install, чтобы положить их снова.",
    loaders_fmt: "Найдены загрузчики модов: {c}",
    no_loaders: "Здесь нет раннера с поддержкой модов — может не загрузиться.",
    install_btn: "INSTALL",
    uninstall_btn: "UNINSTALL",
    update_install_btn: "ОБНОВИТЬ",
    outdated_status: "Доступна новая версия: нажмите ОБНОВИТЬ (игра закрыта).",
    close_game: "Некоторые файлы ещё заняты: закройте игру и раннер и снова нажмите UNINSTALL.",
    installed_fmt: "Установлено — {c} загрузит при старте",
    installed_warn: "Установлено — но раннера с поддержкой модов здесь нет",
    removed_ok: "CptnTrainer.dll удалена из папки mods",
    removed_none: "Там нечего удалять — забыто",
    nothing_installed: "ничего не установлено",
    no_runner_exe: "в этой папке нет exe раннера",
    pick_folder_title: "Выберите папку раннера — где лежит vodka.exe / larp.exe / tequila.exe",
    confirm_inject_fmt: "{c} не похож на известный порт игры — всё равно внедрить трейнер?",
    confirm_inject_title: "Неизвестная цель",
    elevate_ask: "Windows запретила доступ к игре. Возможно, она запущена от администратора.\n\nПерезапустить CptnTrainer от имени администратора?",
};

/// العربية — التغطية نفسها.
pub const AR: Tr = Tr {
    tab_inject: "الحقن",
    tab_install: "التثبيت",
    tagline: "مشغّل الترينر",
    inject_explainer: "اختر عملية اللعبة — ويعمل الترينر بداخلها.",
    no_processes: "لم تُكتشف أي نافذة بعد.",
    inject_btn: "حقن",
    injecting_btn: "جارٍ الحقن…",
    injected_btn: "تم الحقن ✓",
    inject_hint: "↑ ↓ للاختيار · Enter أو انقر حقن",
    inject_failed_fmt: "فشل الحقن في {c}: {e}",
    injecting_fmt: "جارٍ الحقن في {c}…",
    injected_into_fmt: "تم الحقن في {c} — كل شيء جاهز؛ يمكنك إغلاق هذه النافذة.",
    already_injected_fmt: "الحقن تم مسبقاً في {c} — أغلق النافذة أو أعد تشغيلها.",
    already_loaded_fmt: "الملف CptnTrainer.dll محمّل بالفعل في {c}. أعد تشغيل اللعبة قبل الحقن مجدداً.",
    select_first: "اختر تطبيقاً من القائمة أولاً.",
    no_process_status: "لم تُكتشف عملية · إعادة البحث بعد 5 ث",
    process_count_fmt: "العمليات: {c} · تحديث تلقائي كل 5 ث",
    install_how_title: "كيف يعمل",
    install_how: [
        "يُنسخ CptnTrainer.dll إلى مجلد mods الخاص بالمشغّل، بجانب ملفه التنفيذي.",
        "مشغلات عائلة LarpCity (مثل vodka وCNF وغيرها) تحمّل تلقائياً كل ملف dll",
        "في ذلك المجلد قبل بدء اللعبة — فيعمل الترينر معها أياً كان المشغّل.",
        "ولا يُعدَّل أي شيء في اللعبة.",
    ],
    install_do_title: "ما عليك فعله",
    install_steps: [
        "1.  اضغط Install واختر مجلد المشغّل — الذي يحتوي على",
        "     vodka.exe أو larp.exe أو tequila.exe — وليس مجلد اللعبة.",
        "2.  شغّل اللعبة كالمعتاد — وسيظهر الترينر من تلقاء نفسه.",
        "3.  زر Uninstall يحذف الملف المنسوخ — ولا يمس شيئاً آخر.",
    ],
    install_note: [
        "جُرّب على vodka ومشغلات LarpCity — وإن لم يعمل على مشغّلك",
        "فاستخدم الطريقة التقليدية — فالحقن يعمل دائماً.",
    ],
    install_status_title: "الحالة",
    install_not_installed: "غير مثبت — اضغط Install لإعداده.",
    installed_status: "مثبت — يُحمَّل الترينر مع كل تشغيل.",
    missing_status: "المجلد محفوظ، لكن الملفات مفقودة:",
    place_again: "اضغط Install لوضعها من جديد.",
    loaders_fmt: "محمّلات التعديلات المكتشفة: {c}",
    no_loaders: "لا يوجد مشغّل هنا يدعم التعديلات — قد لا يُحمَّل.",
    install_btn: "INSTALL",
    uninstall_btn: "UNINSTALL",
    update_install_btn: "تحديث",
    outdated_status: "إصدار جديد جاهز: اضغط تحديث (واللعبة مغلقة).",
    close_game: "بعض الملفات ما زالت قيد الاستخدام: أغلق اللعبة والمشغّل ثم اضغط UNINSTALL مجدداً.",
    installed_fmt: "تم التثبيت — سيحمّله {c} عند البدء",
    installed_warn: "تم التثبيت — لكن لا مشغّل هنا يدعم التعديلات",
    removed_ok: "أُزيل CptnTrainer.dll من مجلد mods",
    removed_none: "لا شيء لإزالته هناك — تم النسيان",
    nothing_installed: "لا شيء مثبت",
    no_runner_exe: "لا يوجد ملف مشغّل في هذا المجلد",
    pick_folder_title: "اختر مجلد المشغّل — الذي يحتوي على vodka.exe / larp.exe / tequila.exe",
    confirm_inject_fmt: "{c} ليس مشغّل لعبة معروفاً — هل تحقن الترينر فيه رغم ذلك؟",
    confirm_inject_title: "هدف غير معروف",
    elevate_ask: "رفض Windows الوصول إلى اللعبة. ربما تعمل بصلاحيات المسؤول.\n\nهل تعيد تشغيل CptnTrainer كمسؤول الآن؟",
};

/// The current language's strings.
pub fn tr() -> &'static Tr {
    match current() {
        Lang::En => &EN,
        Lang::Fr => &FR,
        Lang::Es => &ES,
        Lang::Tr => &TR_TR,
        Lang::Zh => &ZH,
        Lang::ZhHant => &ZH_HANT,
        Lang::De => &DE,
        Lang::Pt => &PT,
        Lang::Ru => &RU,
        Lang::Ar => &AR,
    }
}
