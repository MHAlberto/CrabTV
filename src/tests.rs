use super::*;
#[test]
fn pairing() {
    let mut p = Pairing::default();
    let code = p.issue();
    for _ in 0..5 {
        assert!(p.pair("x").is_none())
    }
    assert!(p.pair(&code).is_none());
    let code = p.issue();
    p.pin.as_mut().unwrap().1 = Instant::now();
    assert!(p.pair(&code).is_none());
    let code = p.issue();
    let t = p.pair(&code).unwrap();
    assert!(p.valid(&t));
    assert!(p.pair(&code).is_none());
}
#[test]
fn origin() {
    let mut h = HeaderMap::new();
    h.insert("host", "127.0.0.1:8080".parse().unwrap());
    assert!(!access(&h, "127.0.0.1:8080"));
    h.insert("origin", "http://127.0.0.1:8080".parse().unwrap());
    assert!(access(&h, "127.0.0.1:8080"));
    assert!(!access(&h, "evil.test"));
}
#[test]
fn validation() {
    for s in [
        r#"{"op":"key","key":"Alt"}"#,
        r#"{"op":"open","id":"a","cmd":"x"}"#,
        r#"{"op":"move","x":99999,"y":1}"#,
    ] {
        assert!(serde_json::from_str::<Action>(s).is_err())
    }
    assert!(desktop::registry(r#"[{"id":"a","name":"X","url":"file:///tmp"}]"#).is_err());
    assert_eq!(
        desktop::registry(include_str!("../apps.json"))
            .unwrap()
            .len(),
        13
    );
}
#[test]
fn remote_permissions() {
    let s = Site {
        core: Arc::new(Mutex::new(Core {
            auth: Pairing::default(),
            desktop: None,
            apps: desktop::registry(include_str!("../apps.json")).unwrap(),
            remote: String::new(),
            network: "",
        })),
        host: "192.168.0.1:8081".into(),
        local: false,
        slots: Arc::new(Semaphore::new(1)),
        retired: tokio::sync::watch::channel(false).1,
    };
    let key = r#"{"op":"key","key":"Up"}"#;
    assert!(login(&s, Login::Tv).is_none());
    assert_eq!(dispatch(&s, "", key).unwrap()["denied"], true);
    let code = s.core.lock().unwrap().auth.issue();
    let (t, _) = login(&s, Login::Pair { code }).unwrap();
    assert_eq!(dispatch(&s, &t, key).unwrap()["ok"], true);
    for cmd in [
        "issue",
        "revoke",
        r#"{"op":"quit"}"#,
        "update",
        r#"{"op":"toggle","id":"apple"}"#,
        r#"{"op":"autostart","on":true}"#,
        r#"{"op":"power","mode":"Off"}"#,
        r#"{"op":"open","id":"other"}"#,
    ] {
        assert!(dispatch(&s, &t, cmd).is_err())
    }
    s.core.lock().unwrap().auth = Pairing::default();
    assert_eq!(dispatch(&s, &t, key).unwrap()["denied"], true);
}
#[test]
fn late_network_updates_tv() {
    let tv = Site {
        core: Arc::new(Mutex::new(Core {
            auth: Pairing::default(),
            desktop: None,
            apps: vec![],
            remote: String::new(),
            network: "",
        })),
        host: "127.0.0.1:8080".into(),
        local: true,
        slots: Arc::new(Semaphore::new(1)),
        retired: tokio::sync::watch::channel(false).1,
    };
    let (_, hello) = login(&tv, Login::Tv).unwrap();
    assert_eq!(hello["address"], "");
    for address in ["http://192.168.1.20:8081", "http://10.0.0.2:8081", ""] {
        tv.core.lock().unwrap().remote = address.into();
        assert_eq!(dispatch(&tv, "", "ping").unwrap()["address"], address);
    }
}

#[tokio::test]
async fn occupied_then_recovered() {
    use network::{Remote, Source};
    let core = Arc::new(Mutex::new(Core {
        desktop: None,
        apps: vec![],
        remote: String::new(),
        network: "",
        auth: Pairing::default(),
    }));
    let mut service = Remote::default();
    let occupied = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = occupied.local_addr().unwrap();
    for source in [Source::Disabled, Source::Mock] {
        service.refresh(&core, source, addr.port()).await.unwrap();
        assert!(core.lock().unwrap().remote.is_empty());
    }
    assert!(core.lock().unwrap().network.contains("ocupado"));
    drop(occupied);
    service
        .refresh(&core, Source::Mock, addr.port())
        .await
        .unwrap();
    assert_eq!(core.lock().unwrap().remote, format!("http://{addr}"));
    let _socket = tokio::net::TcpStream::connect(addr).await.unwrap();
    service
        .refresh(&core, Source::Disabled, addr.port())
        .await
        .unwrap();
    assert!(core.lock().unwrap().remote.is_empty());
    assert!(TcpListener::bind(addr).await.is_ok());
    for ip in ["0.0.0.0", "8.8.8.8", "127.0.0.1", "disabled", "bad"] {
        assert_eq!(Source::configured(false, Some(ip.into())).address(), None);
    }
    assert_eq!(
        Source::configured(true, Some("192.168.1.4".into())).address(),
        Some(Ipv4Addr::LOCALHOST)
    );
}
