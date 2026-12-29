# CrabTV

Centro multimedia experimental para **Ubuntu 24.04 AMD64 con GNOME en Xorg**. El PC ejecuta las plataformas. El teléfono envía órdenes a través de la red local. No se transmite la pantalla.

**0.1.0-alpha.2** para pruebas en una cuenta de Ubuntu dedicada. Hace falta Google Chrome de escritorio instalado por separado. El mando usa HTTP sin cifrar. Úsalo solo en una red privada de confianza y escribe las contraseñas directamente en el PC. Aún falta validar el uso diario con televisor y teléfono físicos.

## Instalación y primer uso

1. Descarga y descomprime el artefacto `crabtv-amd64` de una [ejecución correcta de Ubuntu](https://github.com/MHAlberto/CrabTV/actions/workflows/ci.yml). Desde la carpeta extraída ejecuta lo siguiente.

   ```bash
   sha256sum -c SHA256SUMS
   sudo apt install ./crabtv_0.1.0~alpha.2_amd64.deb
   ```

2. En la pantalla de acceso de Ubuntu selecciona tu cuenta y **Ubuntu en Xorg** desde el engranaje. Inicia sesión y abre CrabTV desde Aplicaciones. Si falla, ejecuta `crabtv doctor` y luego `crabtv start` en una terminal sin sudo.
3. En la TV elige **Vincular teléfono**. Escanea el QR con el móvil en la misma red y abre el enlace. El QR contiene solo la dirección del mando. Introduce las ocho cifras antes de dos minutos. Cada código permite cinco intentos. Solo hay un mando vinculado a la vez.
4. Usa las flechas y OK. **Inicio** cierra la plataforma y devuelve el foco al menú. **Arrastrar** mantiene pulsado el botón izquierdo hasta volver a tocarlo. En **Ajustes → Sonidos** puedes silenciar el inicio y la navegación. El logo animado aparece al abrir el lanzador, después del inicio de sesión. En **Ajustes** puedes desvincular el mando, abrir paneles de GNOME, controlar la energía o salir al escritorio.
5. Activa **Ajustes → Modo TV** o ejecuta `crabtv enable`. En la siguiente sesión gráfica se abrirá el lanzador. Puede verse el escritorio durante el arranque. Para evitar introducir la clave al encender, el propietario puede habilitar explícitamente el inicio automático en Usuarios de Ubuntu. Cualquier persona con acceso físico tendría acceso a esa cuenta. CrabTV deja intactos GDM y el cifrado del disco.

## Actualizar, recuperar y desinstalar

Cierra CrabTV antes de actualizar. Instala el nuevo archivo con `sudo apt install ./nombre-del-paquete.deb`. Las preferencias y los perfiles de Chrome permanecen en tu cuenta.

Para recuperar Ubuntu usa **Salir a Ubuntu** o cierra la ventana del lanzador con Alt+F4. Si falla el escritorio, entra con el mismo usuario en una consola con Ctrl+Alt+F3. Desactiva el arranque y, si deseas quitar el programa, elimina el paquete.

```bash
crabtv disable
sudo apt remove crabtv
```

Si activaste el acceso automático en Ubuntu, desactívalo también en Usuarios. Si desinstalaste sin ejecutar disable, la entrada de inicio queda inactiva por TryExec. Revisa `~/.config/autostart/crabtv.desktop` antes de retirarla. Para borrar preferencias y sesiones de plataformas, revisa y elimina solo las carpetas de CrabTV indicadas en la [guía](GUIA.md). La desinstalación las conserva.

## Proyecto

- [Configuración, desarrollo, pruebas y limitaciones](GUIA.md)
- [Decisiones, protocolo y seguridad](ARQUITECTURA.md)
- [Historial y próximos pasos](CHANGELOG.md)

Licencia propuesta para el código propio MIT, pendiente de aprobación del titular. Las marcas y servicios pertenecen a sus respectivos propietarios.
