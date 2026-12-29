# CrabTV 0.1.0

Convierte un PC con Ubuntu Desktop 24.04 AMD64 en un centro multimedia con mando web. Requiere Google Chrome instalado por separado, Xorg y GDM3 para el arranque directo.

Descarga **crabtv_0.1.0_amd64.deb** y **SHA256SUMS** en la misma carpeta.

```bash
sha256sum -c SHA256SUMS
sudo apt install ./crabtv_0.1.0_amd64.deb
```

Abre CrabTV desde Aplicaciones en Ubuntu en Xorg. En Ajustes puedes activar o desactivar el arranque directo, gestionar 13 plataformas y agregar rutas HTTPS. Para vincular el teléfono escanea el QR y confirma el PIN. Las próximas versiones se instalan desde Buscar actualización tras verificar la firma y autorizar el cambio.

**Antes de activar el inicio automático** ten en cuenta que cualquier persona con acceso físico podrá usar la cuenta. Recomendamos una cuenta dedicada. El mando usa HTTP sin cifrar. Utilízalo solo en redes de confianza y evita introducir contraseñas en él.

**Pruebas**. Rust, Playwright, X11 en pantalla virtual, instalación y reinstalación, restauración de ajustes con configuración de GDM aislada y desinstalación. La activación del modo TV se revierte con `sudo crabtv tv-off`.

**Pendiente en hardware real**. Encendido y acceso automático completo, audio HDMI, DRM de cada servicio, suspensión y uso con móviles físicos. Falta probar la actualización entre dos versiones públicas. Las capturas son de pruebas en navegador.

[Sitio web](https://mhalberto.github.io/CrabTV/) · [Guía](https://github.com/MHAlberto/CrabTV/blob/main/GUIA.md) · [Informar de un problema](https://github.com/MHAlberto/CrabTV/issues)
