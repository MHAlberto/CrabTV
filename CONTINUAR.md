# Continuar CrabTV

**Plan activo** · [0.2.0 — Mandos de confianza](planes/0.2.0.md)

**Punto de partida** · 0.1.0 publicada. [0.1.1](planes/0.1.1.md) en validación, sin publicar. La web y los planes se mantienen por separado de los paquetes.

## Al recibir «continúa»

1. Ejecuta `git status -sb` y revisa el historial, este archivo y la primera casilla pendiente del plan activo. Si hay trabajo parcial, comprueba primero su estado.
2. Empieza por una prueba de regresión que reproduzca el problema. Implementa, prueba y sigue con las demás tareas alcanzables de la misma versión. Empieza el desarrollo sin volver a solicitar el contexto.
3. Al completar cada tarea, marca su casilla y registra las comprobaciones. Si falta hardware, identifica las pruebas pendientes sin dar por validado lo que solo se simuló. Continúa con las tareas independientes.
4. Actualiza CHANGELOG.md, GUIA.md, la documentación afectada y el estado del plan. Ejecuta `node scripts/roadmap.mjs` y `node scripts/roadmap.mjs --check`. Revisa los cambios con `git diff --check`. Haz commits descriptivos.
5. Al terminar la implementación, prepara el paquete de prueba y deja constancia de su ubicación. No marques una versión como publicada hasta que exista la release pública. Si queda pendiente únicamente validación física o publicación, anótala y señala cuál es el siguiente trabajo de desarrollo disponible. No repitas tareas ya verificadas.

## Primer cambio de 0.2.0

Documenta en ARQUITECTURA.md el modelo de confianza para HTTPS y WSS, el alta inicial, la renovación de certificados y la revocación. Escribe primero una prueba que impida enviar credenciales persistentes por una conexión sin cifrar. Implementa el transporte seguro y comprueba reconexión y caducidad antes de guardar mandos. Mantén el PIN y los tokens fuera de las URL y de los registros.

## Comprobaciones

- Preparación y dependencias en [GUIA.md](GUIA.md). Compila la interfaz antes de Rust porque el ejecutable incorpora dist y el módulo QR.
- `npm ci`, `npm run build`, `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, `cargo build --locked`.
- `node scripts/test.mjs` en Linux o `node scripts/test.mjs target/debug/crabtv.exe` en Windows. Si falla el npm del perfil, usa el npm que viene con Node. No dejes un mock abierto en los puertos de prueba.
- En Linux, `cargo build --release --locked` y `bash scripts/package.sh`. Los scripts de integración GDM y X11 de CI son para entornos desechables. No actives el inicio automático en el equipo de desarrollo.
- Para las páginas usa [planes/README.md](planes/README.md). Conserva la descarga estable mientras se trabaja en la siguiente versión.

## Registro de relevo

- 0.1.1 · Código en 9028377. En Windows pasaron diez pruebas Rust, Clippy y el ensayo en Chrome. Se reprodujo y corrigió el inicio sin IP. Se probaron cambios de dirección simulados, puerto 8081 ocupado y liberado, PIN, revocación, foco, catálogo vacío y nombres largos. El QR se decodificó con 7 y 13 aplicaciones a 720p, 1080p y 4K.
- [Ubuntu 24.04 en GitHub Actions](https://github.com/MHAlberto/CrabTV/actions/runs/52751268949) · Auditorías, pruebas Rust y Chromium, instalación de 0.1.0 firmada, actualización con APT, preferencias conservadas, reinstalación, GDM aislado y retirada. Xvfb comprobó la liberación del arrastre, la orden bloqueada, la recuperación de Chrome y la salida voluntaria. El límite de fallos repetidos se probó en Rust.
- Candidato local en `target/candidate-0.1.1/crabtv_0.1.1_amd64.deb` con SHA256SUMS. La clave temporal del ensayo no firma una publicación. No crear etiqueta ni publicar sin autorización específica.
- Pendiente en equipo real con autorización · encendido en frío, HDMI, Wi-Fi y teléfonos físicos, fallos consecutivos del navegador, reproducción DRM, suspensión y regreso a Ubuntu. También falta comprobar el actualizador de Ajustes entre dos versiones públicas.
- Siguiente acción · iniciar el modelo de confianza y la prueba de transporte del plan 0.2.0.
