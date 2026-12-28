#![windows_subsystem = "windows"]

mod dictation;
mod hotkey;
mod mic;
mod paste;
mod prefs;
mod settings;

use std::sync::Mutex;
use std::sync::mpsc::{Sender, channel};

use dictation::{Command, State};
use settings::{AUTO, Settings};
use tauri::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{
    App, AppHandle, LogicalSize, Manager, PhysicalPosition, RunEvent, WebviewWindow, Window, WindowEvent, Wry,
};

const LANGS: [(&str, &str); 4] =
    [("ru", "Русский"), ("en", "English"), ("uk", "Українська"), (AUTO, "Определять язык (может ошибаться)")];
/// Side of the button window, logical pixels.
const SIZE: f64 = 72.0;
/// Distance from the button to the bottom right corner of the work area on first launch, logical pixels.
const MARGIN: f64 = 24.0;

/// Menu of the button and also of the tray icon.
struct AppMenu {
    menu: Menu<Wry>,
    langs: Vec<CheckMenuItem<Wry>>,
    paste: CheckMenuItem<Wry>,
}

impl AppMenu {
    fn new(app: &App, settings: &Settings) -> tauri::Result<AppMenu> {
        let menu = Menu::new(app)?;
        let mut langs = Vec::new();
        for (code, name) in LANGS {
            let on = settings.lang == code;
            let item = CheckMenuItem::with_id(app, code, name, true, on, None::<&str>)?;
            menu.append(&item)?;
            langs.push(item);
        }
        let name = "Вставлять в активное поле";
        let paste = CheckMenuItem::with_id(app, "paste", name, true, settings.paste, None::<&str>)?;
        menu.append_items(&[
            &PredefinedMenuItem::separator(app)?,
            &paste,
            &MenuItem::with_id(app, "settings", "Настройки…", true, None::<&str>)?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "quit", "Выход", true, None::<&str>)?,
        ])?;
        Ok(AppMenu { menu, langs, paste })
    }

    /// Sets the check marks according to the settings.
    fn sync(&self, settings: &Settings) {
        for item in &self.langs {
            let _ = item.set_checked(*item.id() == settings.lang.as_str());
        }
        let _ = self.paste.set_checked(settings.paste);
    }
}

#[tauri::command]
fn toggle(commands: tauri::State<Sender<Command>>) {
    let _ = commands.send(Command::Toggle);
}

#[tauri::command]
fn current_state(state: tauri::State<Mutex<State>>) -> State {
    state.lock().unwrap().clone()
}

#[tauri::command]
fn menu(window: WebviewWindow, menu: tauri::State<AppMenu>) -> tauri::Result<()> {
    window.popup_menu(&menu.menu)
}

fn main() {
    // Staying on top, the hotkey and pasting exist only in X11. In a Wayland session the program uses XWayland.
    #[cfg(target_os = "linux")]
    if std::env::var_os("GDK_BACKEND").is_none() {
        unsafe { std::env::set_var("GDK_BACKEND", "x11") }; // there are no other threads yet
    }
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|_, _, _| {}))
        .plugin(hotkey::plugin())
        .invoke_handler(tauri::generate_handler![
            toggle,
            current_state,
            menu,
            prefs::settings_view,
            prefs::save_settings,
            prefs::pause_hotkey,
            prefs::hotkey_status
        ])
        .on_menu_event(on_menu)
        .on_window_event(on_window)
        .setup(setup)
        .build(tauri::generate_context!())
        .expect("не удалось запустить приложение")
        .run(|app, event| {
            if let RunEvent::Exit = event {
                prefs::update(app, |_| {}); // the button may have been moved
            }
        });
}

fn setup(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    let settings = Settings::load(&prefs::path(app.handle()));
    let app_menu = AppMenu::new(app, &settings)?;
    TrayIconBuilder::new()
        .icon(app.default_window_icon().ok_or("нет значка")?.clone())
        .tooltip("Voice Dictation")
        .menu(&app_menu.menu)
        .build(app)?;

    let window = app.get_webview_window("main").ok_or("нет окна")?;
    // Windows does not let a new window be narrower than ~136 pixels; minWidth in the config works only later.
    window.set_size(LogicalSize::new(SIZE, SIZE))?;
    // WebView content does not report its size to GTK, and without an explicit request the window would be 200×200.
    #[cfg(target_os = "linux")]
    gtk::prelude::WidgetExt::set_size_request(&window.gtk_window()?, SIZE as i32, SIZE as i32);
    place(&window, settings.position)?;
    window.show()?;

    let (commands, on_command) = channel::<Command>();
    let keys = settings.hotkey.clone();
    app.manage(app_menu);
    app.manage(commands);
    app.manage(Mutex::new(settings));
    app.manage(Mutex::new(State::LOADING));
    if let Err(e) = hotkey::set(app.handle(), &keys) {
        eprintln!("{e}"); // the button and the settings window show by themselves that the combination does not work
    }
    let handle = app.handle().clone();
    std::thread::spawn(move || dictation::run(handle, on_command));
    #[cfg(feature = "fake-mic")]
    if std::env::var_os("STT_OPEN_SETTINGS").is_some() {
        prefs::open(app.handle());
    }
    Ok(())
}

fn on_window(window: &Window, event: &WindowEvent) {
    let app = window.app_handle();
    match (window.label(), event) {
        ("main", WindowEvent::Moved(p)) => {
            // While the window is being placed at startup, the settings are not managed yet.
            if let Some(settings) = app.try_state::<Mutex<Settings>>() {
                settings.lock().unwrap().position = Some((p.x, p.y));
            }
        }
        // The window may have been closed while choosing a combination, when the previous one is disabled.
        (prefs::WINDOW, WindowEvent::Destroyed) => prefs::pause_hotkey(app.clone(), false),
        _ => {}
    }
}

fn on_menu(app: &AppHandle, event: MenuEvent) {
    match event.id().as_ref() {
        "quit" => app.exit(0),
        "settings" => prefs::open(app),
        "paste" => prefs::update(app, |s| s.paste = !s.paste),
        lang => prefs::update(app, |s| s.lang = lang.to_string()),
    }
}

/// Puts the button back in its previous place, or in the bottom right corner if no screen covers that place anymore.
fn place(window: &WebviewWindow, saved: Option<(i32, i32)>) -> tauri::Result<()> {
    let size = window.outer_size()?;
    let visible = |&(x, y): &(i32, i32)| {
        let (cx, cy) = (x + size.width as i32 / 2, y + size.height as i32 / 2);
        window.available_monitors().is_ok_and(|ms| {
            ms.iter().any(|m| {
                let (p, s) = (m.position(), m.size());
                (p.x..p.x + s.width as i32).contains(&cx) && (p.y..p.y + s.height as i32).contains(&cy)
            })
        })
    };
    if let Some((x, y)) = saved.filter(visible) {
        return window.set_position(PhysicalPosition::new(x, y));
    }
    if let Some(m) = window.primary_monitor()? {
        let (area, margin) = (m.work_area(), (MARGIN * m.scale_factor()) as i32);
        let x = area.position.x + area.size.width as i32 - size.width as i32 - margin;
        let y = area.position.y + area.size.height as i32 - size.height as i32 - margin;
        window.set_position(PhysicalPosition::new(x, y))?;
    }
    Ok(())
}
