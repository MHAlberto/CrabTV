# Continuar CrabTV

**Plan activo** · [0.1.1 — Estabilidad y recuperación](planes/0.1.1.md)

**Punto de partida** · 0.1.0 publicada. El trabajo funcional de 0.1.1 aún no ha comenzado. La web y los planes se mantienen por separado de los paquetes.

## Al recibir «continúa»

1. Ejecuta `git status -sb` y revisa el historial, este archivo y la primera casilla pendiente del plan activo. Si hay trabajo parcial, comprueba primero su estado.
2. Empieza por una prueba de regresión que reproduzca el problema. Implementa, prueba y sigue con las demás tareas alcanzables de la misma versión. Empieza el desarrollo sin volver a solicitar el contexto.
3. Al completar cada tarea, marca su casilla y registra las comprobaciones. Si falta hardware, identifica las pruebas pendientes sin dar por validado lo que solo se simuló. Continúa con las tareas independientes.
4. Actualiza CHANGELOG.md, GUIA.md, la documentación afectada y el estado del plan. Ejecuta `node scripts/roadmap.mjs` y `node scripts/roadmap.mjs --check`. Revisa los cambios con `git diff --check`. Haz commits descriptivos.
5. Al terminar la implementación, prepara el paquete de prueba y deja constancia de su ubicación. No marques una versión como publicada hasta que exista la release pública. Si queda pendiente únicamente validación física o publicación, anótala y señala cuál es el siguiente trabajo de desarrollo disponible. No repitas tareas ya verificadas.

## Primer cambio de 0.1.1

Reproducir un inicio sin interfaz privada seguida de la aparición del Wi-Fi. En src/main.rs, separar la escucha local de la TV de la disponibilidad del mando. Diseñar una fuente de direcciones sustituible en pruebas para simular ausencia de IP, conexión, cambio y pérdida. Mantener CRABTV_IP=disabled, el modo mock en loopback y la verificación exacta de Host y Origin. Probar que no se abre una escucha pública. Después actualizar el QR en web/main.ts aun cuando el catálogo no cambie.

## Comprobaciones

- Preparación y dependencias en [GUIA.md](GUIA.md). Compila la interfaz antes de Rust porque el ejecutable incorpora dist y el módulo QR.
- `npm ci`, `npm run build`, `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, `cargo build --locked`.
- `node scripts/test.mjs` en Linux o `node scripts/test.mjs target/debug/crabtv.exe` en Windows. Si falla el npm del perfil, usa el npm que viene con Node. No dejes un mock abierto en los puertos de prueba.
- En Linux, `cargo build --release --locked` y `bash scripts/package.sh`. Los scripts de integración GDM y X11 de CI son para entornos desechables. No actives el inicio automático en el equipo de desarrollo.
- Para las páginas usa [planes/README.md](planes/README.md). Conserva la descarga estable mientras se trabaja en la siguiente versión.

## Registro de relevo

- Base verificada en 0.1.0 con siete pruebas Rust, navegador, Xvfb y GDM aislado. No hay verificación física de HDMI, encendido, DRM, suspensión ni transición entre dos versiones públicas.
- Regresión observada al activar las 13 aplicaciones a 1280 × 720. La página midió 1119 px de alto y el QR empezaba en 842 px.
- Siguiente acción concreta · escribir la prueba de red tardía en src/tests.rs y ejecutar cargo test.
