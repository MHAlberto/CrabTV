use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    env, fs,
    io::Write,
    path::PathBuf,
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct App {
    pub id: String,
    pub name: String,
    pub url: String,
    #[serde(default)]
    pub hidden: bool,
}

pub fn registry(raw: &str) -> Result<Vec<App>> {
    let apps: Vec<App> = serde_json::from_str(raw)?;
    let mut ids = HashSet::new();
    for a in &apps {
        ensure!(
            !a.id.is_empty()
                && a.id.len() <= 32
                && a.id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
                && ids.insert(&a.id),
            "Identificador inválido o repetido"
        );
        let url = url::Url::parse(&a.url)?;
        ensure!(
            url.scheme() == "https"
                && url.username().is_empty()
                && url.password().is_none()
                && !a.name.trim().is_empty(),
            "Revisa nombre y URL HTTPS"
        );
    }
    Ok(apps)
}
pub fn base(key: &str, default: &str) -> Result<PathBuf> {
    Ok(env::var_os(key)
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or(
            PathBuf::from(
                env::var_os("HOME")
                    .or_else(|| env::var_os("USERPROFILE"))
                    .context("Falta HOME")?,
            )
            .join(default),
        ))
}
pub fn config() -> Result<PathBuf> {
    Ok(base("XDG_CONFIG_HOME", ".config")?.join("crabtv"))
}
pub fn autostart() -> Result<PathBuf> {
    Ok(base("XDG_CONFIG_HOME", ".config")?.join("autostart/crabtv.desktop"))
}
const ENTRY: &str = "[Desktop Entry]\nType=Application\nName=CrabTV\nTryExec=/usr/bin/crabtv\nExec=/usr/bin/crabtv start\n";
pub fn enable(on: bool) -> Result<()> {
    let file = autostart()?;
    if file.try_exists()? {
        ensure!(
            fs::read_to_string(&file)? == ENTRY,
            "Entrada personalizada, revisa {}",
            file.display()
        );
        if !on {
            fs::remove_file(file)?;
        }
    } else if on {
        fs::create_dir_all(file.parent().context("Ruta XDG inválida")?)?;
        fs::File::create_new(file)?.write_all(ENTRY.as_bytes())?;
    }
    Ok(())
}
pub fn apps() -> Result<Vec<App>> {
    let path = config()?.join("apps.json");
    if path.try_exists()? {
        let mut current = registry(&fs::read_to_string(path)?)?;
        for mut default in registry(include_str!("../apps.json"))? {
            if !current.iter().any(|app| app.id == default.id) {
                default.hidden = true;
                current.push(default);
            }
        }
        Ok(current)
    } else {
        registry(include_str!("../apps.json"))
    }
}
pub fn check_browser() -> Result<()> {
    chrome().map(|_| ())
}
pub fn startup_sound() {
    if config().is_ok_and(|dir| !dir.join("muted").exists()) {
        std::thread::spawn(|| {
            for _ in 0..12 {
                if run("wpctl", &["get-volume", "@DEFAULT_AUDIO_SINK@"]).is_ok() {
                    let _ = run("pw-play", &["--volume=0.4", "/usr/share/crabtv/boot.wav"]);
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(150));
            }
        });
    }
}
fn chrome() -> Result<&'static str> {
    [
        "/usr/bin/google-chrome-stable",
        "/usr/bin/google-chrome",
        "/usr/bin/chromium",
    ]
    .into_iter()
    .find(|p| std::path::Path::new(p).exists())
    .context("Instala Google Chrome para Linux")
}
fn launch(url: &str, profile: &str) -> Result<Child> {
    let dir = base("XDG_DATA_HOME", ".local/share")?
        .join("crabtv")
        .join(profile);
    fs::create_dir_all(&dir)?;
    Ok(Command::new(chrome()?)
        .args([
            "--no-first-run",
            "--no-default-browser-check",
            "--disable-background-mode",
            "--ozone-platform=x11",
            "--start-fullscreen",
        ])
        .arg(format!("--user-data-dir={}", dir.display()))
        .arg(format!("--app={url}"))
        .stderr(Stdio::null())
        .stdout(Stdio::null())
        .spawn()?)
}
fn run(bin: &str, args: &[&str]) -> Result<String> {
    let out = Command::new("timeout")
        .args(["-k", "1s", "3s", bin])
        .args(args)
        .output()?;
    ensure!(out.status.success(), "Falló {bin}");
    Ok(String::from_utf8(out.stdout)?.trim().to_owned())
}
fn x(args: &[&str]) -> Result<String> {
    run("xdotool", args)
}
fn close(child: &mut Child) -> Result<()> {
    if child.try_wait()?.is_none() {
        run("kill", &["-TERM", &child.id().to_string()])?;
        for _ in 0..30 {
            if child.try_wait()?.is_some() {
                return Ok(());
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        bail!("Chrome sigue abierto");
    }
    Ok(())
}
#[derive(Default)]
struct Recovery {
    restarts: std::collections::VecDeque<Instant>,
    retry_at: Option<Instant>,
}
impl Recovery {
    fn due(&mut self, now: Instant) -> Result<bool> {
        while self
            .restarts
            .front()
            .is_some_and(|t| now.duration_since(*t) >= Duration::from_secs(60))
        {
            self.restarts.pop_front();
        }
        ensure!(
            self.restarts.len() < 3,
            "Chrome falló repetidamente. Vuelve a Ubuntu con sudo crabtv tv-off"
        );
        let delay = 1 << self.restarts.len();
        let when = *self
            .retry_at
            .get_or_insert(now + Duration::from_secs(delay));
        if now < when {
            return Ok(false);
        }
        self.retry_at = None;
        self.restarts.push_back(now);
        Ok(true)
    }
}
pub struct Desktop {
    tv: Child,
    media: Option<Child>,
    drag: bool,
    quitting: bool,
    launcher: String,
    recovery: Recovery,
}
impl Drop for Desktop {
    fn drop(&mut self) {
        self.release();
        if let Some(c) = &mut self.media {
            let _ = close(c);
        }
        let _ = close(&mut self.tv);
    }
}
#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", deny_unknown_fields)]
pub enum Action {
    Open { id: String },
    Key { key: Key },
    Move { x: i16, y: i16 },
    Text { text: String },
    Click { button: Button },
    Home,
    Volume { mode: Volume },
    Power { mode: Power },
    Settings { page: Page },
    Autostart { on: bool },
    Sound { on: bool },
    Quit,
}
#[derive(Deserialize)]
pub enum Key {
    Up,
    Down,
    Left,
    Right,
    Return,
    Escape,
    BackSpace,
    Space,
    F11,
    Play,
    Pause,
}
#[derive(Deserialize)]
pub enum Button {
    Left,
    Right,
    Double,
    Down,
    Up,
    ScrollUp,
    ScrollDown,
}
#[derive(Deserialize)]
pub enum Volume {
    Up,
    Down,
    Mute,
}
#[derive(Deserialize)]
pub enum Power {
    Suspend,
    Off,
    Restart,
}
#[derive(Deserialize)]
pub enum Page {
    Sound,
    Display,
    Bluetooth,
    Network,
}
impl Desktop {
    pub fn start(addr: &str) -> Result<Self> {
        ensure!(
            env::var("XDG_SESSION_TYPE").as_deref() == Ok("x11"),
            "Selecciona Ubuntu en Xorg al iniciar sesión"
        );
        ensure!(
            run("id", &["-u"])? != "0",
            "Ejecuta CrabTV como usuario normal"
        );
        Ok(Self {
            tv: launch(&format!("http://{addr}/tv"), "launcher")?,
            media: None,
            drag: false,
            quitting: false,
            launcher: format!("http://{addr}/tv"),
            recovery: Recovery::default(),
        })
    }
    pub fn running(&mut self) -> Result<bool> {
        if let Some(c) = &mut self.media
            && c.try_wait()?.is_some()
        {
            self.media = None;
            self.release();
        }
        let Some(exit) = self.tv.try_wait()? else {
            return Ok(true);
        };
        if self.quitting || exit.success() {
            return Ok(false);
        }
        self.release();
        if self.recovery.due(Instant::now())? {
            eprintln!("Recuperando la ventana de CrabTV…");
            if let Ok(child) = launch(&self.launcher, "launcher") {
                self.tv = child;
            }
        }
        Ok(true)
    }
    pub fn release(&mut self) {
        if self.drag {
            self.drag = x(&["mouseup", "1"]).is_err();
        }
    }
    fn home(&mut self) -> Result<()> {
        self.release();
        if let Some(c) = &mut self.media {
            close(c)?;
            self.media = None;
        }
        x(&[
            "search",
            "--onlyvisible",
            "--pid",
            &self.tv.id().to_string(),
            "windowactivate",
        ])?;
        Ok(())
    }
    fn focus(&self) -> Result<()> {
        let pid = x(&["getactivewindow", "getwindowpid"])?.parse::<u32>()?;
        ensure!(
            pid == self.tv.id() || self.media.as_ref().is_some_and(|m| m.id() == pid),
            "Ventana externa"
        );
        Ok(())
    }
    pub fn execute(&mut self, a: Action, apps: &[App]) -> Result<()> {
        match a {
            Action::Open { id } => {
                let app = apps
                    .iter()
                    .find(|v| v.id == id && !v.hidden)
                    .context("Aplicación desconocida")?;
                self.home()?;
                self.media = Some(launch(&app.url, "media")?);
            }
            Action::Home => self.home()?,
            Action::Volume { mode } => {
                run(
                    "wpctl",
                    match mode {
                        Volume::Mute => &["set-mute", "@DEFAULT_AUDIO_SINK@", "toggle"][..],
                        Volume::Up => &["set-volume", "-l", "1", "@DEFAULT_AUDIO_SINK@", "5%+"],
                        Volume::Down => &["set-volume", "@DEFAULT_AUDIO_SINK@", "5%-"],
                    },
                )?;
            }
            Action::Power { mode } => {
                run(
                    "systemctl",
                    &[match mode {
                        Power::Suspend => "suspend",
                        Power::Off => "poweroff",
                        Power::Restart => "reboot",
                    }],
                )?;
            }
            Action::Settings { page } => {
                std::thread::spawn(move || {
                    let _ = Command::new("gnome-control-center")
                        .args([match page {
                            Page::Sound => "sound",
                            Page::Display => "display",
                            Page::Bluetooth => "bluetooth",
                            Page::Network => "network",
                        }])
                        .status();
                });
            }
            Action::Autostart { .. } => bail!("Se requiere autorización independiente"),
            Action::Sound { on } => {
                let dir = config()?;
                let path = dir.join("muted");
                if !on {
                    fs::create_dir_all(dir)?;
                    fs::write(path, [])?;
                } else if path.try_exists()? {
                    fs::remove_file(path)?;
                }
            }
            Action::Quit => {
                self.quitting = true;
                close(&mut self.tv)?;
            }
            Action::Key { key } => {
                self.focus()?;
                use Key::*;
                x(&[
                    "key",
                    match key {
                        Up => "Up",
                        Down => "Down",
                        Left => "Left",
                        Right => "Right",
                        Return => "Return",
                        Escape if self.media.is_some() => "alt+Left",
                        Escape => "Escape",
                        BackSpace => "BackSpace",
                        Space => "space",
                        F11 => "F11",
                        Play => "XF86AudioPlay",
                        Pause => "XF86AudioPause",
                    },
                ])?;
            }
            Action::Move { x: dx, y: dy } => {
                self.focus()?;
                x(&[
                    "mousemove_relative",
                    "--",
                    &dx.clamp(-300, 300).to_string(),
                    &dy.clamp(-300, 300).to_string(),
                ])?;
            }
            Action::Click { button } => {
                use Button::*;
                if matches!(button, Up) {
                    self.release();
                    return Ok(());
                }
                self.focus()?;
                self.drag |= matches!(button, Down);
                x(match button {
                    Down => &["mousedown", "1"][..],
                    Double => &["click", "--repeat", "2", "1"],
                    Right => &["click", "3"],
                    ScrollUp => &["click", "4"],
                    ScrollDown => &["click", "5"],
                    _ => &["click", "1"],
                })?;
            }
            Action::Text { text } => {
                ensure!(
                    text.len() <= 512 && !text.chars().any(char::is_control),
                    "Texto inválido"
                );
                self.focus()?;
                let mut c = Command::new("timeout")
                    .args(["-k", "1s", "4s", "xdotool"])
                    .args(["type", "--delay", "2", "--file", "-"])
                    .stdin(Stdio::piped())
                    .stderr(Stdio::null())
                    .spawn()?;
                c.stdin
                    .take()
                    .context("stdin")?
                    .write_all(text.as_bytes())?;
                ensure!(c.wait()?.success(), "Error de escritura");
            }
        }
        Ok(())
    }
}
pub fn doctor() {
    if let Ok(bin) = chrome() {
        println!(
            "Chrome: {}",
            run(bin, &["--version"])
                .unwrap_or_else(|_| "No responde. Comprueba la instalación".into())
        );
    }
    if env::var("XDG_SESSION_TYPE").as_deref() != Ok("x11") {
        println!("Elige Ubuntu en Xorg antes de abrir la TV.")
    }

    for (cmd, args) in [
        ("uname", vec!["-m"]),
        ("lsb_release", vec!["-ds"]),
        ("wpctl", vec!["status"]),
        ("wpctl", vec!["get-volume", "@DEFAULT_AUDIO_SINK@"]),
        (
            "systemctl",
            vec!["--user", "is-active", "pipewire", "wireplumber"],
        ),
        ("xrandr", vec!["--listmonitors"]),
        ("xdotool", vec!["getactivewindow"]),
        ("hostname", vec!["-I"]),
        ("systemctl", vec!["--user", "is-system-running"]),
    ] {
        println!("{cmd}: {}",run(cmd,&args).unwrap_or_else(|_|"No disponible. Comprueba la sesión y las dependencias.".into()));
    }
    println!(
        "Sesión {:?}, navegador {:?}, registro {:?}, inicio {:?}. DRM requiere una prueba de reproducción.",
        env::var("XDG_SESSION_TYPE"),
        chrome(),
        apps().map(|a| a.len()),
        autostart().map(|p| p.exists())
    );
}

#[cfg(test)]
mod recovery_tests {
    use super::*;
    #[test]
    fn retry_budget() {
        let mut r = Recovery::default();
        let origin = Instant::now();
        for (start, delay) in [(0, 1), (1, 2), (3, 4)] {
            assert!(!r.due(origin + Duration::from_secs(start)).unwrap());
            assert!(r.due(origin + Duration::from_secs(start + delay)).unwrap());
        }
        assert!(r.due(origin + Duration::from_secs(8)).is_err());
        assert!(!r.due(origin + Duration::from_secs(68)).unwrap());
    }
    #[cfg(target_os = "linux")]
    #[test]
    fn slow_process_expires() {
        let start = Instant::now();
        assert!(run("sleep", &["20"]).is_err());
        assert!(start.elapsed() < Duration::from_secs(8));
    }
}
