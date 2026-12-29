use crate::desktop::{self, App};
use anyhow::{Context, Result, ensure};
use axum::{
    extract::Path,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    fs,
    io::Write,
    net::{Ipv4Addr, ToSocketAddrs},
    path::PathBuf,
    process::Command,
};
use url::Url;

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", deny_unknown_fields)]
pub enum Change {
    Add { name: String, url: String },
    Toggle { id: String },
    Remove { id: String },
    Earlier { id: String },
}
fn cache(id: &str) -> Result<PathBuf> {
    ensure!(
        id.starts_with("user-")
            && id.len() <= 32
            && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'),
        "ID"
    );
    Ok(desktop::base("XDG_CACHE_HOME", ".cache")?
        .join("crabtv")
        .join(id))
}
pub fn visible(apps: &[App]) -> Vec<Value> {
    apps.iter()
        .filter(|a| !a.hidden)
        .map(|a| json!({"id":a.id,"name":a.name,"cached":cache(&a.id).is_ok_and(|p|p.exists())}))
        .collect()
}
fn save(apps: &[App]) -> Result<()> {
    let root = desktop::config()?;
    fs::create_dir_all(&root)?;
    let temp = root.join(format!("apps-{}.tmp", rand::random::<u64>()));
    let mut f = fs::File::create_new(&temp)?;
    f.write_all(&serde_json::to_vec_pretty(apps)?)?;
    f.sync_all()?;
    fs::rename(temp, root.join("apps.json"))?;
    Ok(())
}
pub fn change(apps: &mut Vec<App>, change: Change, mock: bool) -> Result<()> {
    let mut next = apps.clone();
    let mut fetch = None;
    let mut remove = None;
    match change {
        Change::Add { name, url } => {
            let parsed = Url::parse(url.trim())?;
            let domain = parsed.domain().context("Dominio")?;
            ensure!(
                parsed.scheme() == "https"
                    && domain.contains('.')
                    && !domain.ends_with(".local")
                    && parsed.port().is_none()
                    && parsed.username().is_empty()
                    && parsed.password().is_none()
                    && url.len() <= 1024
                    && !name.trim().is_empty()
                    && name.len() <= 64
                    && next.len() < 64
                    && !next.iter().any(|a| a.url == parsed.as_str()),
                "URL o nombre inválidos"
            );
            let id = format!("user-{:016x}", rand::random::<u64>());
            next.push(App {
                id: id.clone(),
                name: name.trim().into(),
                url: parsed.to_string(),
                hidden: false,
            });
            fetch = Some((id, parsed));
        }
        Change::Toggle { id } => {
            let a = next.iter_mut().find(|a| a.id == id).context("ID")?;
            a.hidden = !a.hidden;
        }
        Change::Remove { id } => {
            remove = Some(cache(&id)?);
            next.retain(|a| a.id != id);
        }
        Change::Earlier { id } => {
            let i = next.iter().position(|a| a.id == id).context("ID")?;
            next.swap(i, i.saturating_sub(1));
        }
    }
    if !mock {
        save(&next)?;
        if let Some(p) = remove {
            let _ = fs::remove_file(p);
        }
        if let Some((id, url)) = fetch {
            std::thread::spawn(move || {
                let _ = download(&id, url);
            });
        }
    }
    *apps = next;
    Ok(())
}
fn public(ip: Ipv4Addr) -> bool {
    let [a, b, _, _] = ip.octets();
    !ip.is_private()
        && !ip.is_loopback()
        && !ip.is_link_local()
        && !ip.is_documentation()
        && a > 0
        && a < 224
        && !(a == 100 && (64..128).contains(&b))
        && !(a == 198 && (b == 18 || b == 19))
        && !(a == 192 && b == 0)
}
fn mime(data: &[u8]) -> Option<&'static str> {
    if data.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("image/png")
    } else if data.starts_with(&[0, 0, 1, 0]) {
        Some("image/x-icon")
    } else if data.starts_with(&[255, 216, 255]) {
        Some("image/jpeg")
    } else if data.starts_with(b"RIFF") && data.get(8..12) == Some(b"WEBP") {
        Some("image/webp")
    } else {
        None
    }
}
fn linked_icon(page: &str, base: &Url) -> Option<Url> {
    page.split('<')
        .filter_map(|part| part.split_once('>'))
        .filter(|(tag, _)| tag.starts_with("link ") && tag.contains("icon"))
        .find_map(|(tag, _)| {
            let href = tag.split_once("href=")?.1;
            let quote = href.chars().next()?;
            if !matches!(quote, '"' | '\'') {
                return None;
            }
            let url = base.join(href[1..].split_once(quote)?.0).ok()?;
            (url.origin() == base.origin() && url.username().is_empty() && url.password().is_none())
                .then_some(url)
        })
}
fn download(id: &str, mut url: Url) -> Result<()> {
    let host = url.domain().context("Dominio")?.to_owned();
    let ip = (host.as_str(), 443)
        .to_socket_addrs()?
        .find_map(|addr| match addr.ip() {
            std::net::IpAddr::V4(ip) if public(ip) => Some(ip),
            _ => None,
        })
        .context("Sin IPv4 pública")?;
    url.set_query(None);
    url.set_fragment(None);
    let mut candidates = vec![
        url.join("/favicon.png")?,
        url.join("/apple-touch-icon.png")?,
        url.join("/favicon.ico")?,
        url.clone(),
    ];
    let mut page = true;
    while let Some(url) = candidates.pop() {
        let out = Command::new("/usr/bin/curl")
            .args([
                "-q",
                "--silent",
                "--fail",
                "--globoff",
                "--noproxy",
                "*",
                "--proto",
                "=https",
                "--resolve",
                &format!("{host}:443:{ip}"),
                "--max-time",
                "5",
                "--max-filesize",
                "262144",
                url.as_str(),
            ])
            .output()?;
        if page {
            page = false;
            if out.status.success()
                && let Some(icon) = linked_icon(&String::from_utf8_lossy(&out.stdout), &url)
            {
                candidates.push(icon);
            }
            continue;
        }
        if out.status.success() && out.stdout.len() <= 262144 && mime(&out.stdout).is_some() {
            let path = cache(id)?;
            fs::create_dir_all(path.parent().context("Caché")?)?;
            fs::File::create_new(path)?.write_all(&out.stdout)?;
            break;
        }
    }
    Ok(())
}
pub async fn icon(Path(id): Path<String>) -> Response {
    if let Ok(path) = cache(&id)
        && let Ok(data) = fs::read(path)
        && let Some(kind) = mime(&data)
    {
        return (
            [
                ("content-type", kind),
                ("x-content-type-options", "nosniff"),
            ],
            data,
        )
            .into_response();
    }
    StatusCode::NOT_FOUND.into_response()
}
pub fn update() -> &'static str {
    let cmd = "/usr/lib/crabtv/update";
    let check = Command::new(cmd).arg("check").status();
    match check.ok().and_then(|s| s.code()) {
        Some(0) => "Ya tienes la versión publicada más reciente.",
        Some(10) => {
            if Command::new("/usr/bin/pkexec")
                .args([cmd, "install"])
                .status()
                .is_ok_and(|s| s.success())
            {
                "Actualización verificada. Reinicia para usarla."
            } else {
                "No se instaló. Revisa la autorización, la firma o la conexión."
            }
        }
        _ => "No se pudo consultar GitHub. Comprueba la conexión.",
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn custom() {
        let mut list = vec![];
        for url in [
            "file:///tmp/x",
            "https://127.0.0.1/",
            "https://name:pass@example.org",
            "http://example.org/",
            "https://device.local/",
        ] {
            assert!(
                change(
                    &mut list,
                    Change::Add {
                        name: "X".into(),
                        url: url.into()
                    },
                    true
                )
                .is_err()
            );
        }
        change(
            &mut list,
            Change::Add {
                name: "Canal".into(),
                url: "https://example.org/tv".into(),
            },
            true,
        )
        .unwrap();
        assert!(visible(&list)[0].get("url").is_none());
        let id = list[0].id.clone();
        change(&mut list, Change::Toggle { id: id.clone() }, true).unwrap();
        assert!(visible(&list).is_empty());
        change(&mut list, Change::Remove { id }, true).unwrap();
        assert!(list.is_empty());
        let base = Url::parse("https://example.org/watch").unwrap();
        assert_eq!(
            linked_icon("<link rel='icon' href='/brand.png'>", &base)
                .unwrap()
                .path(),
            "/brand.png"
        );
        assert!(
            linked_icon(
                "<link rel='icon' href='https://other.example/a.ico'>",
                &base
            )
            .is_none()
        );
        assert!(cache("user-../../etc").is_err());
        assert!(!public(Ipv4Addr::LOCALHOST));
        assert!(!public(Ipv4Addr::new(169, 254, 169, 254)));
        assert!(mime(b"<svg>").is_none());
    }
}
