use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::{env, fs, io::Write, path::Path, process::Command};

const CONF: &str = "/etc/gdm3/custom.conf";
const STATE: &str = "/var/lib/crabtv/boot.json";
const BEGIN: &str = "# CrabTV begin";
const END: &str = "# CrabTV end";
const OLD: &str = "# CrabTV saved: ";
const SESSION: &str = "crabtv";
pub fn active() -> bool {
    Path::new(STATE).exists()
}

#[derive(Serialize, Deserialize)]
struct Previous {
    uid: u32,
    name: String,
    session: String,
    kind: String,
}

fn block(name: &str) -> String {
    format!("{BEGIN}\nAutomaticLoginEnable=True\nAutomaticLogin={name}\n{END}\n")
}
fn activate(conf: &str, name: &str) -> Result<String> {
    ensure!(
        !name.is_empty()
            && name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"_-.".contains(&b)),
        "Nombre de cuenta incompatible"
    );
    ensure!(!conf.contains("# CrabTV"), "Ya existe una sección CrabTV");
    let mut out = String::new();
    let (mut daemon, mut found) = (false, false);
    for line in conf.split_inclusive('\n') {
        let t = line.trim();
        if t.starts_with('[') {
            daemon = t == "[daemon]";
            if daemon {
                ensure!(!found && line.ends_with('\n'), "Sección daemon ambigua");
                found = true;
                out.push_str(line);
                out.push_str(&block(name));
                continue;
            }
        }
        if daemon && let Some((key, val)) = t.split_once('=') {
            match key.trim() {
                "TimedLoginEnable" | "AutomaticLoginEnable" => {
                    ensure!(
                        matches!(val.trim().to_ascii_lowercase().as_str(), "false" | "0"),
                        "Ya hay acceso automático o temporizado. Desactívalo primero en Ubuntu"
                    );
                    if key.trim() == "AutomaticLoginEnable" {
                        out.push_str(OLD)
                    }
                }
                "AutomaticLogin" => out.push_str(OLD),
                _ => (),
            }
        }
        out.push_str(line);
    }
    ensure!(found, "Falta [daemon] en GDM");
    Ok(out)
}
fn restore(conf: &str, name: &str) -> Result<String> {
    let section = block(name);
    if !conf.contains(BEGIN) && !conf.contains(END) && !conf.contains(OLD) {
        return Ok(conf.to_owned());
    }
    ensure!(
        conf.matches(&section).count() == 1,
        "Se modificó el bloque CrabTV en GDM. Revísalo antes de desactivar"
    );
    Ok(conf
        .replacen(&section, "", 1)
        .split_inclusive('\n')
        .map(|line| line.strip_prefix(OLD).unwrap_or(line))
        .collect())
}
fn atomic(path: &str, bytes: &[u8]) -> Result<()> {
    let dest = Path::new(path);
    let temp = dest.with_extension(format!("tmp-{}", rand::random::<u64>()));
    let mut file = fs::File::create_new(&temp)?;
    let result = (|| -> Result<()> {
        if dest.exists() {
            file.set_permissions(fs::metadata(dest)?.permissions())?;
        }
        file.write_all(bytes)?;
        file.sync_all()?;
        fs::rename(&temp, dest)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}
fn account(uid: u32, property: &str, value: Option<&str>) -> Result<String> {
    let path = format!("/org/freedesktop/Accounts/User{uid}");
    let mut cmd = Command::new("/usr/bin/busctl");
    cmd.env_clear().args([
        "--system",
        "--json=short",
        "--timeout=10",
        if value.is_some() {
            "call"
        } else {
            "get-property"
        },
        "org.freedesktop.Accounts",
        &path,
        "org.freedesktop.Accounts.User",
    ]);
    if let Some(v) = value {
        cmd.args([&format!("Set{property}"), "s", v]);
    } else {
        cmd.arg(property);
    }
    let output = cmd.output()?;
    ensure!(
        output.status.success(),
        "AccountsService no pudo gestionar {property}"
    );
    if value.is_some() {
        return Ok(String::new());
    }
    let json: serde_json::Value = serde_json::from_slice(&output.stdout)?;
    Ok(json["data"]
        .as_str()
        .context("Respuesta inválida de AccountsService")?
        .to_owned())
}
fn rollback(prev: &Previous) -> Result<()> {
    let conf = fs::read_to_string(CONF)?;
    let original = restore(&conf, &prev.name)?;
    if original != conf {
        atomic(CONF, original.as_bytes())?;
    }
    ensure!(
        account(prev.uid, "UserName", None)? == prev.name,
        "Cambió la identidad del usuario. Acceso automático retirado"
    );
    let session = account(prev.uid, "Session", None)?;
    if session == SESSION || session == prev.session {
        if account(prev.uid, "SessionType", None)? == "x11" {
            account(prev.uid, "SessionType", Some(&prev.kind))?;
        }
        if session == SESSION {
            account(prev.uid, "Session", Some(&prev.session))?;
        }
    }
    fs::remove_file(STATE)?;
    Ok(())
}
// Invoked only by the installed binary after administrator authorization.
pub fn admin(on: bool) -> Result<()> {
    ensure!(
        Command::new("/usr/bin/id").arg("-u").output()?.stdout == b"0\n",
        "Se requiere autorización administrativa"
    );
    fs::create_dir_all("/var/lib/crabtv")?;
    let lock = fs::File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open("/var/lib/crabtv/boot.lock")?;
    lock.try_lock().context("Otra operación está en curso")?;
    if !on && !active() {
        return Ok(());
    }
    ensure!(
        fs::symlink_metadata(CONF)?.is_file(),
        "GDM no usa un archivo de configuración ordinario"
    );
    if !on {
        return rollback(&serde_json::from_slice(&fs::read(STATE)?)?);
    }
    ensure!(!active(), "Modo TV ya configurado");
    ensure!(
        fs::read_to_string("/etc/X11/default-display-manager")?
            .trim()
            .ends_with("/gdm3"),
        "Se requiere GDM3"
    );
    ensure!(
        Path::new("/usr/share/xsessions/crabtv.desktop").is_file(),
        "Instala el paquete completo"
    );
    let uid: u32 = env::var("PKEXEC_UID")
        .or_else(|_| env::var("SUDO_UID"))?
        .parse()?;
    ensure!((1000..65534).contains(&uid), "Selecciona una cuenta normal");
    let found = Command::new("/usr/bin/busctl")
        .env_clear()
        .args([
            "--system",
            "call",
            "org.freedesktop.Accounts",
            "/org/freedesktop/Accounts",
            "org.freedesktop.Accounts",
            "FindUserById",
            "x",
            &uid.to_string(),
        ])
        .output()?;
    ensure!(
        found.status.success(),
        "AccountsService no encuentra la cuenta"
    );
    let prev = Previous {
        uid,
        name: account(uid, "UserName", None)?,
        session: account(uid, "Session", None)?,
        kind: account(uid, "SessionType", None)?,
    };
    ensure!(prev.session != SESSION, "Activa desde el escritorio Ubuntu");
    let conf = fs::read_to_string(CONF)?;
    let next = activate(&conf, &prev.name)?;
    atomic(STATE, &serde_json::to_vec(&prev)?)?;
    let result = (|| -> Result<()> {
        account(uid, "Session", Some(SESSION))?;
        account(uid, "SessionType", Some("x11"))?;
        ensure!(
            account(uid, "Session", None)? == SESSION
                && account(uid, "SessionType", None)? == "x11",
            "GDM no conservó la sesión"
        );
        ensure!(
            fs::read_to_string(CONF)? == conf,
            "GDM cambió durante la operación"
        );
        atomic(CONF, next.as_bytes())
    })();
    if let Err(err) = result {
        rollback(&prev).context("Recupera con sudo crabtv tv-off")?;
        return Err(err);
    }
    Ok(())
}

pub fn request(on: bool) -> Result<()> {
    if on {
        crate::desktop::check_browser()?;
    }
    let status = Command::new("/usr/bin/pkexec")
        .args(["/usr/bin/crabtv", if on { "admin-on" } else { "admin-off" }])
        .status()?;
    ensure!(
        status.success(),
        "Cambio cancelado o rechazado. Comprueba GDM y la cuenta"
    );
    if let Err(e) = crate::desktop::enable(false) {
        eprintln!("Revisa el inicio XDG: {e}");
    }
    Ok(())
}
pub fn cli(on: bool) -> Result<()> {
    if on {
        println!("El equipo entrará a tu cuenta sin contraseña. Recomendamos una cuenta dedicada.");
    }
    if Command::new("/usr/bin/id").arg("-u").output()?.stdout == b"0\n" {
        if on {
            bail!("Ejecuta crabtv tv-on sin sudo para seleccionar tu cuenta")
        }
        admin(false)?;
    } else {
        request(on)?;
    }
    println!(
        "Modo TV {}. El cambio se aplicará al reiniciar.",
        if on { "activado" } else { "desactivado" }
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reversible() {
        let conf = "# Ubuntu\n[daemon]\n# AutomaticLoginEnable=True\nAutomaticLoginEnable = false\nAutomaticLogin=other\n[security]\nDisallowTCP=true\n";
        let next = activate(conf, "mario").unwrap();
        assert_eq!(restore(&next, "mario").unwrap(), conf);
        assert_eq!(
            restore(&(next.clone() + "# local\n"), "mario").unwrap(),
            format!("{conf}# local\n")
        );
        assert!(restore(&next.replace("=mario", "=otro"), "mario").is_err());
        assert!(activate(&next, "mario").is_err());
    }
    #[test]
    fn rejects_unsafe_input() {
        for conf in [
            "[daemon]\nTimedLoginEnable=true",
            "[daemon]\nAutomaticLoginEnable=True\n",
            "[daemon]\n[daemon]\n",
            "[security]\n",
        ] {
            assert!(activate(conf, "tv").is_err())
        }
        assert!(activate("[daemon]\n", "x\nOther=1").is_err());
    }
}
