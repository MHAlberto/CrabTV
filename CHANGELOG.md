# Cambios

## 0.1.0

- Catálogo editable desde la TV con 13 plataformas, accesos HTTPS e iconos locales.
- Actualizaciones de versiones públicas con verificación de firma y autorización administrativa.
- Web, capturas de pruebas y guía de colaboración.
- Quedan pendientes el arranque físico con GDM, HDMI, DRM, suspensión, móviles físicos y actualización entre dos versiones públicas.

## 0.1.0-alpha.3 · En pruebas

- Inicio automático reversible con GDM3 y sesión X11 propia sin escritorio GNOME.
- Autorización administrativa desde Ajustes, recuperación por terminal y reversión al retirar el paquete.
- Tono de arranque al conectar el lanzador con espera breve por PipeWire.

## 0.1.0-alpha.2 · En pruebas

- ViX e iconos oficiales locales en el lanzador y el mando.
- Logo, animación de entrada y efectos de sonido configurables.
- QR generado en el equipo, PIN independiente y cancelación al cerrar el diálogo.
- Mando circular, panel táctil y teclado intercambiables.

## 0.1.0-alpha.1 · En pruebas

- Lanzador Xorg con seis accesos HTTPS, perfiles dedicados y catálogo JSON.
- Mando táctil, PIN temporal, revocación y reconexión.
- Autostart reversible, diagnóstico y paquete Debian AMD64.
- Pruebas de Rust, Playwright y flujo de Ubuntu en GitHub Actions.

## Próximos pasos

1. Verificar reproducción, foco, recuperación, arranque y energía en hardware real. Medir la latencia y el consumo.
2. Proteger el transporte con TLS y ofrecer gestión individual de varios mandos, descubrimiento local y cambios de red.
3. Integrar el portal Wayland previa validación de permisos. Ampliar ajustes de idioma, tema, escalado y catálogo en la TV.
4. Probar actualizaciones entre versiones, supervisión de sesión, Stremio nativo y distribución firmada. Evaluar MPV y HDMI-CEC después del núcleo.
