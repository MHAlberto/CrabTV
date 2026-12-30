# Instalar CrabTV en Ubuntu

La primera instalación se hace desde el escritorio. Prueba el mando y la reproducción antes de activar el inicio automático.

## 1. Prepara el equipo

- Usa Ubuntu Desktop 24.04 LTS en un PC AMD64 con pantalla o televisor conectado por HDMI. Para el modo TV necesitas GDM3.
- Instala [Google Chrome para Linux](https://www.google.com/chrome/) si aún no lo tienes. Descarga el paquete Debian de 64 bits y ábrelo con el instalador de Ubuntu. No necesitas Rust, Node.js ni Python.
- Cierra la sesión de Ubuntu, selecciona tu cuenta y elige Ubuntu en Xorg en el engranaje antes de entrar. CrabTV 0.1.0 necesita X11.
- Conecta el teléfono y el PC a la misma red privada. La descarga inicial y los servicios de streaming requieren Internet. El mando funciona en la red local.

## 2. Descarga e instala

Descarga el [instalador AMD64](https://github.com/MHAlberto/CrabTV/releases/download/v0.1.0/crabtv_0.1.0_amd64.deb) y [SHA256SUMS](https://github.com/MHAlberto/CrabTV/releases/download/v0.1.0/SHA256SUMS) en una misma carpeta vacía. Conserva los nombres. La [versión publicada](https://github.com/MHAlberto/CrabTV/releases/tag/v0.1.0) también incluye la firma del paquete.

En Archivos abre esa carpeta, haz clic derecho en un espacio vacío y elige Abrir en una terminal. Copia las dos líneas juntas.

```bash
sha256sum -c SHA256SUMS &&
sudo apt install ./crabtv_0.1.0_amd64.deb
```

La instalación solo empieza si coincide la suma de comprobación. Si falla, vuelve a descargar ambos archivos de la misma versión. APT pedirá la contraseña de administrador para instalar el programa y sus dependencias. No se activa el acceso automático durante la instalación.

## 3. Abre la TV y vincula el teléfono

- Busca CrabTV en Aplicaciones de Ubuntu y ábrelo como usuario normal. Prueba las flechas y la tecla Enter.
- Selecciona Vincular teléfono en tu televisor. Escanea el QR de tu propia pantalla con la cámara del móvil e introduce el PIN de ocho cifras antes de dos minutos.
- Prueba el volumen, una plataforma y el botón Inicio. En Ajustes → Aplicaciones puedes mostrar más plataformas o agregar una ruta HTTPS.
- El mando actual usa HTTP sin cifrar. Úsalo solo en una red de confianza y escribe las contraseñas directamente en el PC. El QR de las capturas de ejemplo no sirve para vincular tu equipo.

## 4. Activa el modo TV si lo deseas

En Ajustes elige Activar modo TV, acepta el aviso, autoriza el cambio en Ubuntu y reinicia. Si prefieres la terminal, ejecuta este comando sin sudo desde la cuenta que quieres usar.

```bash
crabtv tv-on
```

Cualquiera que encienda el equipo podrá acceder a esa cuenta. Recomendamos una cuenta dedicada. Si Ubuntu ya tiene acceso automático o temporizado, desactívalo primero en Usuarios. El modo TV no omite el desbloqueo de un disco cifrado ni las pantallas de firmware.

## 5. Actualiza o vuelve a Ubuntu

En Ajustes → Buscar actualización puedes instalar una versión publicada más reciente. El actualizador verifica la firma y pide autorización. Reinicia al terminar.

Para recuperar el inicio habitual, elige Desactivar modo TV en Ajustes y reinicia. Si no se abre el menú, pulsa Ctrl + Alt + F3, inicia sesión y ejecuta este comando antes de reiniciar el PC.

```bash
sudo crabtv tv-off
```

Para desinstalar, cierra CrabTV y ejecuta este otro comando. Se conservan las preferencias y los perfiles del navegador.

```bash
sudo apt remove crabtv
```

## Si algo falla

Si no aparece la ventana, comprueba que usas Xorg y que Chrome está instalado. Si falta el QR, espera a que el PC tenga red y vuelve a abrir CrabTV. Comprueba que el router permita la comunicación entre dispositivos y que los puertos 8080 y 8081 estén libres. No abras puertos del router hacia Internet.

```bash
crabtv doctor
```

Consulta la [guía de diagnóstico](https://github.com/MHAlberto/CrabTV/blob/main/GUIA.md) y las [pruebas pendientes en equipos físicos](https://github.com/MHAlberto/CrabTV/releases/tag/v0.1.0).
