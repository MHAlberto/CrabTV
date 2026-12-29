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
        })),
        host: "192.168.0.1:8081".into(),
        local: false,
        slots: Arc::new(Semaphore::new(1)),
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
