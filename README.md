# CrabTV

Centro multimedia experimental para **Ubuntu 24.04 AMD64 con GNOME en Xorg**. El PC ejecuta las plataformas. El teléfono envía órdenes a través de la red local. No se transmite la pantalla.

**0.1.0-alpha.3** para pruebas en una cuenta de Ubuntu dedicada. Hace falta Google Chrome de escritorio instalado por separado. El mando usa HTTP sin cifrar. Úsalo solo en una red privada de confianza y escribe las contraseñas directamente en el PC. Aún falta validar el uso diario con televisor y teléfono físicos.

## Instalación y primer uso

1. Descarga y descomprime el artefacto `crabtv-amd64` de una [ejecución correcta de Ubuntu](https://github.com/MHAlberto/CrabTV/actions/workflows/ci.yml). Desde la carpeta extraída ejecuta lo siguiente.

   ```bash
   sha256sum -c SHA256SUMS
   sudo apt install ./crabtv_0.1.0~alpha.3_amd64.deb
   ```

2. En la pantalla de acceso de Ubuntu selecciona tu cuenta y **Ubuntu en Xorg** desde el engranaje. Inicia sesión y abre CrabTV desde Aplicaciones. Si falla, ejecuta `crabtv doctor` y luego `crabtv start` en una terminal sin sudo.
3. En la TV elige **Vincular teléfono**. Escanea el QR con el móvil en la misma red y abre el enlace. El QR contiene solo la dirección del mando. Introduce las ocho cifras antes de dos minutos. Cada código permite cinco intentos. Solo hay un mando vinculado a la vez.
4. Usa las flechas y OK. **Inicio** cierra la plataforma y devuelve el foco al menú. **Arrastrar** mantiene pulsado el botón izquierdo hasta volver a tocarlo. En **Ajustes → Sonidos** puedes silenciar el inicio y la navegación. El logo animado aparece al abrir el lanzador, después del inicio de sesión. En **Ajustes** puedes desvincular el mando, abrir paneles de GNOME, controlar la energía o salir al escritorio.
5. Desde tu sesión de Ubuntu elige **Ajustes → Activar modo TV**, confirma el aviso y autoriza con la contraseña administrativa. También puedes ejecutar `crabtv tv-on` sin sudo. Reinicia. GDM abrirá automáticamente una sesión X11 de CrabTV con Openbox, sin cargar el escritorio de GNOME. El logo y el sonido comienzan al abrir el lanzador. Para volver, elige **Desactivar modo TV** en Ajustes, autoriza y reinicia.

**Acceso físico**. Durante el modo TV cualquiera que encienda el PC podrá usar tu cuenta. Es preferible una cuenta normal dedicada sin datos personales. La instalación deja desactivado el modo TV. Si hay otro acceso automático o temporizado, desactívalo primero en Usuarios de Ubuntu. No se omiten las pantallas de firmware, arranque o desbloqueo del disco. El llavero de GNOME, si está protegido con contraseña, puede seguir solicitándola.

## Actualizar, recuperar y desinstalar

Cierra CrabTV antes de actualizar. Instala el nuevo archivo con `sudo apt install ./nombre-del-paquete.deb`. Las preferencias y los perfiles de Chrome permanecen en tu cuenta.

Para recuperar Ubuntu de forma permanente desactiva el modo antes de salir. **Cerrar sesión** termina solo la sesión actual. Si la interfaz falla, entra con Ctrl+Alt+F3, inicia sesión y ejecuta el primer comando. Reinicia normalmente. El segundo comando solo se usa si deseas retirar el paquete.

```bash
sudo crabtv tv-off
sudo apt remove crabtv
```

El paquete intenta restaurar el inicio anterior antes de desinstalarse. No edites el bloque administrado de GDM mientras esté activo. Para borrar preferencias y sesiones de plataformas, revisa y elimina solo las carpetas de CrabTV indicadas en la [guía](GUIA.md). La desinstalación las conserva.

## Proyecto

- [Configuración, desarrollo, pruebas y limitaciones](GUIA.md)
- [Decisiones, protocolo y seguridad](ARQUITECTURA.md)
- [Historial y próximos pasos](CHANGELOG.md)

Licencia propuesta para el código propio MIT, pendiente de aprobación del titular. Las marcas y servicios pertenecen a sus respectivos propietarios.
