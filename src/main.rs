mod boot;
mod catalog;
mod desktop;
use anyhow::{Result, bail};
use axum::{
    Router,
    extract::{
        State, WebSocketUpgrade,
        ws::{Message, WebSocket},
    },
    http::{HeaderMap, StatusCode},
    response::{Html, IntoResponse, Response},
    routing::get,
};
use desktop::{Action, App, Desktop};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    net::{Ipv4Addr, UdpSocket},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tokio::{net::TcpListener, sync::Semaphore, time::timeout};

#[derive(Default)]
struct Pairing {
    pin: Option<(String, Instant, u8)>,
    token: Option<(String, Instant)>,
}
impl Pairing {
    fn issue(&mut self) -> String {
        let code = format!("{:08}", rand::random_range(0..100_000_000u32));
        self.pin = Some((code.clone(), Instant::now() + Duration::from_secs(120), 5));
        code
    }
    fn pair(&mut self, candidate: &str) -> Option<String> {
        let (pin, until, left) = self.pin.as_mut()?;
        if *left == 0 || Instant::now() >= *until {
            return None;
        }
        *left -= 1;
        if pin != candidate {
            return None;
        }
        self.pin = None;
        let token = format!("{:032x}", rand::random::<u128>());
        self.token = Some((token.clone(), Instant::now() + Duration::from_secs(43200)));
        Some(token)
    }
    fn valid(&self, t: &str) -> bool {
        self.token
            .as_ref()
            .is_some_and(|(key, end)| key == t && Instant::now() < *end)
    }
}
struct Core {
    auth: Pairing,
    desktop: Option<Desktop>,
    apps: Vec<App>,
    remote: String,
}
#[derive(Clone)]
struct Site {
    core: Arc<Mutex<Core>>,
    host: String,
    local: bool,
    slots: Arc<Semaphore>,
}
#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", deny_unknown_fields)]
enum Login {
    Pair { code: String },
    Resume { token: String },
    Tv,
}
fn access(headers: &HeaderMap, host: &str) -> bool {
    headers.get("host").is_some_and(|h| h == host)
        && headers
            .get("origin")
            .is_some_and(|v| v == format!("http://{host}").as_str())
}
async fn upgrade(State(site): State<Site>, headers: HeaderMap, ws: WebSocketUpgrade) -> Response {
    if !access(&headers, &site.host) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let Ok(slot) = site.slots.clone().try_acquire_owned() else {
        return StatusCode::TOO_MANY_REQUESTS.into_response();
    };
    ws.max_frame_size(2048)
        .max_message_size(2048)
        .on_upgrade(move |s| async move {
            let _slot = slot;
            let _ = session(site, s).await;
        })
}
async fn read(s: &mut WebSocket, sec: u64) -> Result<String> {
    match timeout(Duration::from_secs(sec), s.recv()).await? {
        Some(Ok(Message::Text(t))) => Ok(t.to_string()),
        _ => bail!("Fin"),
    }
}
async fn send(s: &mut WebSocket, data: Value) -> Result<()> {
    timeout(
        Duration::from_secs(4),
        s.send(Message::Text(data.to_string().into())),
    )
    .await??;
    Ok(())
}
fn login(site: &Site, login: Login) -> Option<(String, Value)> {
    let mut c = site.core.lock().ok()?;
    let token = match login {
        Login::Tv if site.local => String::new(),
        Login::Pair { code } if !site.local => c.auth.pair(&code)?,
        Login::Resume { token } if !site.local && c.auth.valid(&token) => token,
        _ => return None,
    };
    Some((
        token.clone(),
        json!({"token":token,"version":env!("CARGO_PKG_VERSION"),"apps":catalog::visible(&c.apps),"catalog":if site.local{Some(&c.apps)}else{None},"address":c.remote,"auto":boot::active(),"dedicated":std::env::var_os("CRABTV_SESSION").is_some(),"sound":desktop::config().is_ok_and(|p|!p.join("muted").exists()),"mock":c.desktop.is_none()}),
    ))
}
fn dispatch(site: &Site, token: &str, raw: &str) -> Result<Value> {
    let mut guard = site.core.lock().map_err(|_| anyhow::anyhow!("Estado"))?;
    let c = &mut *guard;
    if !site.local && !c.auth.valid(token) {
        return Ok(json!({"denied":true}));
    }
    match raw {
        "ping" => {
            return Ok(
                json!({"items":catalog::visible(&c.apps),"pending":c.auth.pin.as_ref().is_some_and(|(_,end,n)| *end>Instant::now() && *n>0),"paired":c.auth.token.as_ref().is_some_and(|(t,_)|c.auth.valid(t))}),
            );
        }
        "cancel" if site.local => {
            c.auth.pin = None;
            return Ok(json!({"ok":true}));
        }
        "issue" if site.local => return Ok(json!({"pin":c.auth.issue()})),
        "revoke" if site.local => {
            c.auth = Pairing::default();
            if let Some(d) = &mut c.desktop {
                d.release()
            }
            return Ok(json!({"paired":false}));
        }
        _ => (),
    }
    if site.local {
        if raw == "update" {
            let real = c.desktop.is_some();
            drop(guard);
            if !real {
                return Ok(json!({"update":"Simulación. No se instalan paquetes."}));
            }
            return Ok(json!({"update":catalog::update()}));
        }
        if let Ok(change) = serde_json::from_str::<catalog::Change>(raw) {
            let mock = c.desktop.is_none();
            let ok = catalog::change(&mut c.apps, change, mock);
            return Ok(if ok.is_ok() {
                json!({"saved":true,"catalog":c.apps,"items":catalog::visible(&c.apps)})
            } else {
                json!({"invalid":true})
            });
        }
    }
    let a: Action = serde_json::from_str(raw)?;
    if !site.local
        && matches!(
            a,
            Action::Power { .. }
                | Action::Sound { .. }
                | Action::Autostart { .. }
                | Action::Quit
                | Action::Settings { .. }
        )
    {
        bail!("Solo TV")
    }
    if let Action::Open { id } = &a
        && !c.apps.iter().any(|a| a.id == *id && !a.hidden)
    {
        bail!("ID")
    }
    if let Action::Autostart { on } = a {
        let real = c.desktop.is_some();
        drop(guard);
        if real && boot::request(on).is_err() {
            return Ok(json!({"bootError":true}));
        }
        return Ok(json!({"ok":true,"auto":on,"changed":true}));
    }
    if let Some(d) = &mut c.desktop {
        d.execute(a, &c.apps)?;
    }
    Ok(json!({"ok":true}))
}
async fn session(site: Site, mut s: WebSocket) -> Result<()> {
    let first = read(&mut s, 8).await?;
    let request = serde_json::from_str(&first)?;
    let ctx = site.clone();
    let Some((token, hello)) = tokio::task::spawn_blocking(move || login(&ctx, request)).await?
    else {
        return send(&mut s, json!({"denied":true})).await;
    };
    if site.local && hello["mock"] == false {
        static SOUND: std::sync::Once = std::sync::Once::new();
        SOUND.call_once(desktop::startup_sound);
    }
    send(&mut s, hello).await?;
    let mut start = Instant::now();
    let mut count = 0;
    while let Ok(raw) = read(&mut s, 60).await {
        if start.elapsed() >= Duration::from_secs(1) {
            start = Instant::now();
            count = 0;
        }
        count += 1;
        if count > 70 {
            break;
        }
        let ctx = site.clone();
        let key = token.clone();
        let reply = tokio::task::spawn_blocking(move || dispatch(&ctx, &key, &raw))
            .await?
            .unwrap_or_else(|_| json!({"error":true}));
        if send(&mut s, reply.clone()).await.is_err() || reply.get("denied").is_some() {
            break;
        }
    }
    if !site.local
        && let Ok(mut c) = site.core.lock()
        && let Some(d) = &mut c.desktop
    {
        d.release()
    }
    Ok(())
}
async fn page() -> Html<&'static str> {
    Html(include_str!("../web/index.html"))
}
async fn asset(axum::extract::Path(name): axum::extract::Path<String>) -> Response {
    macro_rules! serve {
 ($($file:literal => $mime:literal),*) => {
 match name.as_str(){
 $($file => ([("content-type",$mime)],include_bytes!(concat!("../web/assets/",$file)).as_slice()).into_response(),)*
 _=>StatusCode::NOT_FOUND.into_response()
 }
 };
 }
    serve!("crabtv.png"=>"image/png","stremio.png"=>"image/png","netflix.jpg"=>"image/jpeg","max.jpg"=>"image/jpeg","prime.jpg"=>"image/jpeg","disney.jpg"=>"image/jpeg","youtube.jpg"=>"image/jpeg","vix.jpg"=>"image/jpeg","apple.jpg"=>"image/jpeg","paramount.jpg"=>"image/jpeg","crunchyroll.jpg"=>"image/jpeg","pluto.jpg"=>"image/jpeg","twitch.jpg"=>"image/jpeg","plex.jpg"=>"image/jpeg","tick.wav"=>"audio/wav")
}
fn routes(site: Site) -> Router {
    let router = Router::new()
        .route("/", get(page))
        .route("/assets/{name}", get(asset))
        .route("/icon/{id}", get(catalog::icon))
        .route(
            "/qr.js",
            get(|| async {
                (
                    [("content-type", "text/javascript")],
                    include_str!("../node_modules/qrcode-generator/dist/qrcode.mjs"),
                )
            }),
        )
        .route("/health", get(|| async { "ok" }))
        .route("/api/v1/ws", get(upgrade))
        .route(
            "/main.js",
            get(|| async {
                (
                    [("content-type", "text/javascript")],
                    include_str!("../dist/main.js"),
                )
            }),
        )
        .route(
            "/style.css",
            get(|| async {
                (
                    [("content-type", "text/css")],
                    include_str!("../dist/style.css"),
                )
            }),
        );
    let router = if site.local {
        router.route("/tv", get(page))
    } else {
        router
    };
    router.layer(axum::middleware::map_response(|mut res:Response|async move{
 let h=res.headers_mut();
 h.insert("content-security-policy","default-src 'self'; frame-ancestors 'none'; base-uri 'none'; object-src 'none'".parse().unwrap());
 h.insert("cache-control","no-store".parse().unwrap());res
 })).with_state(site)
}
fn address() -> Option<Ipv4Addr> {
    if let Ok(ip) = std::env::var("CRABTV_IP") {
        return ip.parse::<Ipv4Addr>().ok().filter(Ipv4Addr::is_private);
    }
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("192.0.2.1:80").ok()?;
    match socket.local_addr().ok()?.ip() {
        std::net::IpAddr::V4(ip) if ip.is_private() => Some(ip),
        _ => None,
    }
}
#[tokio::main(worker_threads = 2)]
async fn main() -> Result<()> {
    let cmd = std::env::args().nth(1).unwrap_or_else(|| "start".into());
    match cmd.as_str() {
        "version" => {
            println!("{}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        "admin-on" | "admin-off" => return boot::admin(cmd == "admin-on"),
        "tv-on" | "tv-off" => return boot::cli(cmd == "tv-on"),
        "disable" if boot::active() => return boot::cli(false),
        "enable" => return boot::cli(true),
        "disable" | "xdg-off" => return desktop::enable(false),
        "xdg-on" => return desktop::enable(true),
        "doctor" => {
            desktop::doctor();
            println!("Arranque directo: {}", boot::active());
            println!(
                "Puerto local libre: {}",
                TcpListener::bind("127.0.0.1:8080").await.is_ok()
            );
            return Ok(());
        }
        "start" | "mock" => (),
        _ => bail!("crabtv start|mock|tv-on|tv-off|enable|disable|doctor|version"),
    }
    let mock = cmd == "mock";
    let tv = TcpListener::bind("127.0.0.1:8080").await?;
    let ip = if mock {
        Some(Ipv4Addr::LOCALHOST)
    } else {
        address()
    };
    let lan = if let Some(ip) = ip {
        Some(TcpListener::bind((ip, 8081)).await?)
    } else {
        None
    };
    let remote = lan
        .as_ref()
        .and_then(|l| l.local_addr().ok())
        .map(|a| format!("http://{a}"))
        .unwrap_or_default();
    let apps = desktop::apps()?;
    let desktop = if mock {
        None
    } else {
        Some(Desktop::start("127.0.0.1:8080")?)
    };
    let core = Arc::new(Mutex::new(Core {
        auth: Pairing::default(),
        desktop,
        apps,
        remote,
    }));
    for (listener, local) in [(Some(tv), true), (lan, false)] {
        if let Some(l) = listener {
            let host = l.local_addr()?.to_string();
            println!("http://{host}{}", if local { "/tv" } else { "" });
            let router = routes(Site {
                core: core.clone(),
                host,
                local,
                slots: Arc::new(Semaphore::new(12)),
            });
            tokio::spawn(async move {
                if axum::serve(l, router).await.is_err() {
                    eprintln!("Servidor detenido")
                }
            });
        }
    }
    loop {
        tokio::select! {_=tokio::signal::ctrl_c()=>break,_=tokio::time::sleep(Duration::from_secs(1))=>{}}
        if let Ok(mut c) = core.try_lock()
            && let Some(d) = &mut c.desktop
            && !d.running()
        {
            break;
        }
    }
    if let Ok(mut c) = core.lock() {
        c.desktop.take();
    }
    Ok(())
}
#[cfg(test)]
mod tests;
