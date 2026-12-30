use super::*;
use std::net::SocketAddr;
use tokio::{sync::watch, task::JoinHandle};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Source {
    Auto,
    Fixed(Ipv4Addr),
    Disabled,
    Invalid,
    Mock,
}
impl Source {
    pub fn configured(mock: bool, value: Option<String>) -> Self {
        if mock {
            return Self::Mock;
        }
        match value.as_deref() {
            None => Self::Auto,
            Some("disabled") => Self::Disabled,
            Some(s) => s
                .parse::<Ipv4Addr>()
                .ok()
                .filter(Ipv4Addr::is_private)
                .map(Self::Fixed)
                .unwrap_or(Self::Invalid),
        }
    }
    pub fn address(self) -> Option<Ipv4Addr> {
        match self {
            Self::Mock => Some(Ipv4Addr::LOCALHOST),
            Self::Fixed(ip) if ip.is_private() => UdpSocket::bind((ip, 0)).ok().map(|_| ip),
            Self::Auto => {
                let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
                socket.connect("192.0.2.1:80").ok()?;
                match socket.local_addr().ok()?.ip() {
                    std::net::IpAddr::V4(ip) if ip.is_private() => Some(ip),
                    _ => None,
                }
            }
            _ => None,
        }
    }
}

pub struct Server {
    addr: SocketAddr,
    stop: watch::Sender<bool>,
    task: JoinHandle<()>,
}
impl Server {
    pub fn start(listener: TcpListener, core: &Arc<Mutex<Core>>, local: bool) -> Result<Self> {
        let addr = listener.local_addr()?;
        let (stop, retired) = watch::channel(false);
        let router = routes(Site {
            core: core.clone(),
            host: addr.to_string(),
            local,
            slots: Arc::new(Semaphore::new(12)),
            retired,
        });
        let task = tokio::spawn(async move {
            if axum::serve(listener, router).await.is_err() {
                eprintln!("Se detuvo el servicio en {addr}")
            }
        });
        println!("http://{addr}{}", if local { "/tv" } else { "" });
        Ok(Self { addr, stop, task })
    }
    pub async fn stop(self) {
        self.stop.send_replace(true);
        self.task.abort();
        let _ = self.task.await;
    }
}

// Reconcile one sample at a time. Tests supply loopback samples without a real LAN.
#[derive(Default)]
pub struct Remote(Option<Server>);
impl Remote {
    pub async fn refresh(
        &mut self,
        core: &Arc<Mutex<Core>>,
        source: Source,
        port: u16,
    ) -> Result<()> {
        let ip = source.address();
        if let Some(s) = &self.0
            && !s.task.is_finished()
            && ip.is_some_and(|i| s.addr.ip() == i)
        {
            return Ok(());
        }
        if let Some(old) = self.0.take() {
            old.stop().await;
            let mut c = core.lock().map_err(|_| anyhow::anyhow!("Estado"))?;
            c.remote.clear();
            c.auth.pin = None;
        }
        let mut status = match source {
            Source::Disabled => "Mando desactivado",
            Source::Invalid => "Revisa CRABTV_IP",
            _ => "Esperando red privada",
        };
        if let Some(ip) = ip {
            match TcpListener::bind((ip, port)).await {
                Ok(l) => {
                    self.0 = Some(Server::start(l, core, false)?);
                    status = "";
                }
                Err(e) if e.kind() == std::io::ErrorKind::AddrInUse => {
                    status = "Puerto 8081 ocupado. Reintentando…"
                }
                Err(_) => status = "Mando sin conexión. Reintentando…",
            }
        }
        let mut c = core.lock().map_err(|_| anyhow::anyhow!("Estado"))?;
        c.remote = self
            .0
            .as_ref()
            .map(|s| format!("http://{}", s.addr))
            .unwrap_or_default();
        if c.network != status && !status.is_empty() {
            eprintln!("{status}")
        }
        c.network = status;
        Ok(())
    }
    pub async fn stop(self) {
        if let Some(s) = self.0 {
            s.stop().await;
        }
    }
}
