# Arquitectura y decisiones de la primera alfa

## ADR 1 · Proceso único

Axum maneja HTTP y [WebSockets](https://docs.rs/axum/latest/axum/extract/ws/index.html) sobre Tokio. Serde valida enums de Rust. El estado compartido serializa las acciones de escritorio y el trabajo bloqueante sale del bucle asíncrono. Un proceso de Chrome sirve de lanzador y otro perfil persistente aloja una plataforma cada vez. Al volver se envía SIGTERM únicamente al hijo gestionado. Si falla el cierre se rechaza la siguiente apertura. Un cierre voluntario termina el servidor. En la candidata 0.1.1, una salida con error permite hasta tres reintentos en un minuto con espera progresiva.

La CLI pequeña usa std. No requiere Clap, base de datos ni demonio privilegiado. Los recursos compilados se incorporan con include_str! en vez de añadir rust-embed. El tono de inicio se reproduce con pw-play en Ubuntu. El menú reproduce el efecto de navegación tras interacción en Chrome. Se evitan registros de datos de entrada y dependencias de telemetría. En 0.1.1 el bloqueo del escritorio es independiente del estado del servidor. Las utilidades de control tienen tiempos máximos que no se aplican a la instalación con APT.

## ADR 2 · Interfaz

El DOM mantiene foco, diálogo, formularios y controles táctiles. TypeScript estricto y Tailwind se compilan directamente. [Vite](https://vite.dev/guide/) aportaría recarga en desarrollo y empaquetado si aparecen más módulos. [Svelte](https://svelte.dev/) añade un compilador y [Solid](https://docs.solidjs.com/) reactividad fina. [Preact](https://preactjs.com/) es una alternativa compacta si necesitamos componentes y [React](https://react.dev/) ofrece un ecosistema amplio. Las dos vistas pequeñas comparten un módulo y no necesitan aún ese estado adicional. La elección se basa en complejidad, sin comparativas de velocidad inventadas.

## ADR 3 · Linux y distribución

[**xdotool** en Ubuntu](https://manpages.ubuntu.com/manpages/noble/en/man1/xdotool.1.html) aporta XTest y gestión de foco con una dependencia instalable. Se comprueba el PID activo antes de inyectar teclas, texto o puntero. Hay una carrera si el foco cambia durante la operación. X11 no aísla clientes. Se recomienda una cuenta dedicada. Evaluar x11rb con XTest si el coste de un proceso por movimiento resulta alto. Enigo no resuelve las restricciones del compositor. Se descartan evdev y uinput para evitar permisos sobre dispositivos globales.

En Wayland la ruta futura es [RemoteDesktop](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.RemoteDesktop.html) con autorización del usuario, ashpd o zbus y libei donde se admita. Hay que probar persistencia del consentimiento por compositor. No se promete control desatendido. Para audio se usa wpctl y para energía systemctl sujeto a las políticas de la sesión. GNOME conserva pantalla, red y Bluetooth.

[dpkg-deb](https://manpages.debian.org/bookworm/dpkg/dpkg-deb.1.en.html) permite empaquetar el ejecutable, el catálogo y la entrada de escritorio sin scripts de instalación privilegiados. cargo-deb sería otra dependencia de desarrollo. APT gestiona las dependencias del sistema. La sesión X11 instalada en /usr/share/xsessions usa Openbox sin panel ni escritorio GNOME. XDG Autostart queda como opción secundaria. Las actualizaciones se inician localmente desde Ajustes.

## ADR 4 · Modo TV desde el encendido

La [sesión guardada](https://help.gnome.org/system-admin-guide/session-user.html) se lee y cambia mediante AccountsService (Session y SessionType). El programa instalado solicita autorización con pkexec. El servidor sigue sin privilegios. El auxiliar identifica la cuenta por el UID de quien solicita la acción. Guarda los valores previos antes de modificar la sesión y añade un bloque delimitado de [acceso automático](https://help.gnome.org/system-admin-guide/login-automatic.html) en /etc/gdm3/custom.conf. Usa un bloqueo exclusivo y reemplazo atómico. Al desactivarlo retira ese bloque, recupera las líneas anteriores, conserva cambios ajenos al bloque y restaura la sesión si sigue siendo la de CrabTV. Si falla la activación intenta revertirla. El script prerm solo revierte al retirar el paquete.

No se cambia Plymouth ni se altera el cifrado del disco. PipeWire se consulta al conectar la primera interfaz de TV. El tono espera brevemente a que exista una salida. El arranque en frío, la autenticación gráfica y la selección de audio HDMI requieren prueba física.

## Protocolo v1

- GET /health devuelve ok. El lanzador usa /tv solo en 127.0.0.1:8080. El móvil usa / en una IPv4 privada, puerto 8081. No hay mDNS todavía. La selección automática consulta la ruta de salida mediante un socket UDP sin enviar paquetes. En 0.1.1, src/network.rs revisa la dirección cada dos segundos, retira la escucha anterior, cierra sus sesiones e invalida el PIN pendiente. La TV recibe la dirección y el estado en cada ping.
- WebSocket en /api/v1/ws. Host y Origin deben coincidir exactamente con el sitio. Hasta 12 conexiones por escucha, 2048 bytes por mensaje, 70 mensajes por segundo por conexión y 60 segundos de inactividad. El primer mensaje debe llegar en 8 segundos.
- La TV local inicia con `{"op":"tv"}`. Las cadenas simples issue y revoke generan el PIN o anulan la vinculación. cancel invalida solo el PIN pendiente. El móvil envía `{"op":"pair","code":"NNNNNNNN"}` o resume con un campo token. La respuesta incluye el catálogo visible, dirección y estado. El PIN aleatorio es de un uso, dura 120 segundos y se invalida tras cinco errores. La credencial aleatoria de 128 bits dura 12 horas en memoria y sessionStorage. Se comprueba antes de cada orden. Reiniciar, revocar o vincular otro teléfono invalida la anterior.
- ping consulta vinculación. Ejemplos de acción son `{"op":"open","id":"youtube"}`, `{"op":"move","x":8,"y":-2}` y `{"op":"key","key":"Return"}`. Los tipos exhaustivos se definen en src/desktop.rs. Respuestas ok, busy, error o denied. El mando carece de acceso directo a órdenes de administración, pero puede navegar por el menú local. Las acciones de energía piden confirmación en pantalla. Trata a quien tenga el mando como operador de confianza.
- El servidor no interpreta comandos de shell enviados por el cliente. El texto se transmite al proceso de escritura por stdin. No se usan cookies ni tokens en URLs. Se limita la inserción en marcos y la carga de recursos externos. Véanse las [recomendaciones OWASP](https://cheatsheetseries.owasp.org/cheatsheets/WebSocket_Security_Cheat_Sheet.html).

**Riesgo residual importante**. HTTP y WS no protegen contra escucha, suplantación o modificación del tráfico. Una red privada puede incluir equipos hostiles. No uses el mando en redes compartidas o con contraseñas introducidas en el móvil. No redirijas puertos. La interfaz local confía en procesos del propio equipo. La siguiente fase requiere HTTPS y WSS con un certificado de una autoridad privada confiada explícitamente por el teléfono, identidad estable y renovación. Un QR facilitaría el alta, pero por sí solo no cifra el tráfico.

## Recursos

El QR se dibuja localmente con [qrcode-generator](https://github.com/kazuhikoarase/qrcode-generator). El móvil no entrega la dirección a una API de QR. Los iconos se incluyen para identificar cada plataforma y siguen perteneciendo a sus titulares. Fuentes de las fichas oficiales de [Netflix](https://apps.apple.com/mx/app/id363590051), [HBO Max](https://apps.apple.com/mx/app/id1666653815), [Prime Video](https://apps.apple.com/mx/app/id545519333), [Disney+](https://apps.apple.com/mx/app/id1446075923), [YouTube](https://apps.apple.com/mx/app/id544007664), [ViX](https://apps.apple.com/mx/app/id1531467766) y [Stremio Web](https://web.stremio.com/images/icon_196x196.png). Verificar condiciones de marca antes de una distribución estable.

## ADR 5 · Versiones y catálogo

El actualizador consulta releases/latest en GitHub por HTTPS. Solo admite versiones numéricas mayores y comprueba la firma SHA-256 con la clave pública incluida en el paquete antes de inspeccionar el .deb, restringido a crabtv y amd64. Solo el trabajo de etiquetas firma el binario probado con la clave privada del secreto CRABTV_RELEASE_KEY. La rotación requiere distribuir primero una versión que confíe en la nueva clave. La instalación inicial depende del canal de distribución de GitHub. El usuario autoriza la instalación mediante pkexec.

El editor está disponible en la TV. El móvil recibe nombres e identificadores, sin rutas. Los iconos personalizados se buscan en enlaces icon de la misma procedencia y rutas convencionales. La descarga fija una IPv4 pública, restringe HTTPS y tamaño, omite redirecciones y descarta SVG y HTML como imágenes. La caché se guarda en XDG_CACHE_HOME/crabtv. Visitar sitios en Chrome implica confiar en ellos. No agregues enlaces con credenciales ni tokens.

Iconos adicionales de las fichas oficiales de [Apple TV](https://apps.apple.com/us/app/id1174078549), [Paramount+](https://apps.apple.com/us/app/id530168168), [Crunchyroll](https://apps.apple.com/us/app/id329913454), [Pluto TV](https://apps.apple.com/us/app/id751712884), [Twitch](https://apps.apple.com/us/app/id460177396) y [Plex](https://apps.apple.com/us/app/id383457673).
