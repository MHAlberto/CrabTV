# Guía técnica

## Inicio directo y recuperación

En Ubuntu Desktop 24.04 con GDM3, usa `crabtv tv-on` en la cuenta que deba iniciar. Autoriza el diálogo local. Activa **Sonidos** y comprueba la salida HDMI predeterminada. El modo se aplica en el próximo arranque. El comando `crabtv doctor` muestra si existe el registro de arranque directo. Para volver al inicio habitual, usa `crabtv tv-off` y reinicia. En una consola de recuperación usa `sudo crabtv tv-off`. Los alias enable y disable incluyen ahora el modo directo. xdg-on y xdg-off solo controlan el antiguo autoinicio tras acceder al escritorio.

Si se editó manualmente la sección de CrabTV en /etc/gdm3/custom.conf, comprueba las líneas entre los marcadores CrabTV begin y CrabTV end. Restablece el bloque generado antes de repetir la desactivación. Conserva /var/lib/crabtv/boot.json mientras se recupera la sesión. En GDM puedes elegir Ubuntu en el engranaje de acceso. En la sesión ligera algunos paneles propios de GNOME pueden requerir entrar al escritorio habitual.

## Configuración

Se respetan XDG_CONFIG_HOME y XDG_DATA_HOME. Por defecto, los perfiles del navegador están en `~/.local/share/crabtv/{launcher,media}`. Contienen información privada. No los compartas. Para modificar las plataformas, copia el catálogo solo si aún no lo tienes.

```bash
cfg="${XDG_CONFIG_HOME:-$HOME/.config}/crabtv"
mkdir -p "$cfg"
cp -n /usr/share/crabtv/apps.json "$cfg/apps.json"
```

Edita la matriz JSON y reinicia. El orden es el del menú. Cada objeto lleva id alfanumérico único de hasta 32 bytes, admite guiones, name, url HTTPS sin credenciales y opcionalmente hidden booleano. Para restablecer el catálogo mueve el archivo a una copia de respaldo. No se admiten ejecutables definidos por el teléfono.

## Diagnóstico

- Sin ventana, revisa `echo "$XDG_SESSION_TYPE"`, `crabtv doctor` y la presencia de /usr/bin/google-chrome-stable. El Chromium distribuido mediante Snap puede tener problemas de confinamiento y perfiles. La sesión Wayland se rechaza explícitamente.
- Sin mando, comprueba el puerto TCP 8081, que la red permita comunicación entre clientes y que no haya VPN interfiriendo. En la 0.1.0, reinicia CrabTV si cambia la IP. Sin ruta predeterminada indica la IPv4 privada de la interfaz con `CRABTV_IP=192.168.1.20 crabtv start`. Usa tu propia IP. `CRABTV_IP=disabled` inicia sin mando. El puerto 8080 se reserva en loopback. Si hay conflicto, cierra la otra instancia. No abras puertos del router.
- Si falla una orden, devuelve el foco a Chrome. Las ventanas externas de GNOME se manejan con periféricos locales. Si una plataforma ignora las teclas multimedia, usa sus controles con el panel táctil. El soporte Unicode depende de X11, de la distribución y del campo activo.
- Sonido y resolución se seleccionan en los paneles de GNOME. Revisa `wpctl status` y `xrandr --listmonitors`. Las políticas locales pueden denegar energía. No cambies permisos globales.
- ViX, Netflix, HBO Max, Prime Video y Disney+ abren las webs oficiales. Comprueba compatibilidad regional, suscripción, Widevine y reproducción en cada cuenta. [Netflix documenta sus requisitos por navegador](https://help.netflix.com/en/node/30081). YouTube depende de códecs y aceleración. Stremio Web puede requerir su servicio local para ciertos contenidos. No se verificaron DRM, HDR, resolución máxima, aceleración ni reproducción de ninguna plataforma.

## Recuperación en la candidata 0.1.1

- Si aparece «Esperando red privada», puedes seguir usando el menú con el teclado. Al conectarse el equipo, escanea el QR actualizado. Si cambió la dirección, abre el nuevo enlace y solicita otro PIN.
- Si el puerto 8081 está ocupado, identifica el proceso con `ss -ltnp 'sport = :8081'`. Cierra la otra instancia si es tuya. CrabTV vuelve a intentarlo automáticamente. Si el conflicto afecta al 8080 local, libera ese puerto y vuelve a iniciar CrabTV.
- Si una orden tarda demasiado, espera el aviso antes de repetirla. Si se cierra Chrome por un fallo, CrabTV intenta recuperarlo hasta tres veces en un minuto. Si se agotan los intentos en modo TV, elige Ubuntu en la pantalla de acceso o usa Ctrl+Alt+F3, inicia sesión y ejecuta `sudo crabtv tv-off`.
- Para revisar los puertos, el navegador, la sesión y el audio, ejecuta `crabtv doctor`.

## Desarrollo en Ubuntu o WSL2

Desde PowerShell, si hace falta una distribución de desarrollo, usa `wsl --install -d Ubuntu-24.04`. Dentro de Ubuntu instala git, build-essential, pkg-config, libssl-dev, dpkg y curl mediante APT. Prepara [Rust estable con rustup](https://rustup.rs/) y [Node 24 con npm](https://nodejs.org/). Estas herramientas solo hacen falta para desarrollar. Trabaja preferentemente en el sistema de archivos Linux.

```bash
git clone https://github.com/MHAlberto/CrabTV.git
cd CrabTV
npm ci
npm run build
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked
npx playwright install --with-deps chromium
node scripts/test.mjs
cargo build --release --locked
bash scripts/package.sh
```

Tras cada cambio web repite npm run build y compila Rust. Para explorar la interfaz, `cargo run -- mock` publica la TV en http://127.0.0.1:8080/tv y el mando en http://127.0.0.1:8081. La simulación valida el protocolo sin ejecutar acciones del sistema. Cierra con Ctrl+C antes de probar otra instancia. WSL no reproduce una sesión de salón.

Para transferir el paquete con SSH previamente autorizado, usa `scp *.deb SHA256SUMS usuario@equipo:~/`. Comprueba la huella del host, inicia sesión con `ssh usuario@equipo`, verifica la suma e instala según el README. Abre la aplicación desde la sesión gráfica.

## Verificación y rendimiento

El script de empaquetado extrae en un directorio temporal y repite xdg-on y xdg-off. CI añade reinstalación de la misma versión, Xvfb y retirada en un ejecutor desechable. El ensayo también instala la 0.1.0 firmada y comprueba que al actualizar al candidato se conserven el catálogo, el silencio y el autoinicio XDG. Usa una clave temporal para el candidato. Queda por verificar el recorrido desde Ajustes entre dos versiones públicas.

Antes de uso diario, en Ubuntu 24.04 físico comprueba por separado arranque en frío, inicio de sesión, navegación a 720p, 1080p y 4K, cambio entre las siete plataformas, retorno, audio HDMI, texto con acentos, gestos desde Safari y Chrome, suspensión, reanudación, revocación, apagado y recuperación tras desactivar. Verifica también que un segundo teléfono sin PIN no tiene control.

Mide el tamaño con `wc -c dist/* *.deb`. Toma muestras en reposo y durante reproducción con `ps -eo pid,ppid,comm,rss,%cpu`. Separa Rust y los árboles de Chrome launcher y media mediante PPID. Para memoria compartida usa PSS de /proc/PID/smaps_rollup en lugar de sumar RSS. Registra modelo, red, resolución y carga. Mide desde lanzamiento hasta foco visible y usa los tiempos WebSocket del navegador para 100 órdenes secuenciales, mediana y percentil 95. Distingue acuse del servidor de respuesta visible en pantalla.
