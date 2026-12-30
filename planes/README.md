# Planes de actualización

[Hoja de ruta web](https://mhalberto.github.io/CrabTV/ruta/) · [Relevo de desarrollo](../CONTINUAR.md) · [Instalación](../INSTALACION.md)

Cada archivo de versión genera una página en `site/ruta/VERSION/index.html`. El orden es numérico. La primera línea contiene un título de nivel 1. La siguiente contiene el estado Publicada, Próxima, En desarrollo, En validación o Planificada. El tercer párrafo resume la versión. Bajo «## Cambios» y «## Comprobación» se usan casillas Markdown. Las notas de «## Desarrollo» quedan en el repositorio y no se insertan en la página.

1. Edita el Markdown. Marca solo cambios terminados y comprobaciones realizadas. Usa una sola versión activa. Para añadir otra, copia el formato de 0.2.0.
2. Ejecuta `node scripts/roadmap.mjs` desde la raíz y verifica con `node scripts/roadmap.mjs --check`. No se requieren dependencias externas para generar HTML. Incluye el resultado en el mismo commit.
3. Al publicar, actualiza también CONTINUAR.md, CHANGELOG.md y los enlaces de instalación en la portada si cambian los requisitos. La guía debe enlazar a la última versión marcada Publicada. Actualiza INSTALACION.md al cambiar de versión.
4. Comprueba en navegador el índice, los enlaces de anterior y siguiente, la guía y el diseño móvil. El flujo Pages vuelve a comprobar los archivos antes de desplegarlos.
