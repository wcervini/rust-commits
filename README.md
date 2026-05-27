# rust-commits

Herramienta de automatización y gestión del flujo de trabajo de Git escrita en Rust. Permite preparar mensajes basados en los archivos en _stage_, aplicar convenciones estándar (Conventional Commits), gestionar el versionado semántico (SemVer) automáticamente e incrementar las versiones directamente en los archivos `CHANGELOG.md` y `Cargo.toml`.

---

## Características

- **Búsqueda Automática de la Raíz:** Localiza automáticamente la raíz del repositorio Git para evitar ejecuciones erróneas fuera de carpetas controladas.
- **Inspección de Stage Inteligente:** Examina los archivos en espera (`git add`) y genera un archivo borrador llamado `.messajes` con estadísticas descriptivas y las diferencias (_diff_) comentadas.
- **Soporte de Anexado Continuo:** Si realizas modificaciones extra y agregas nuevos archivos, la herramienta añadirá las diferencias al final del borrador actual sin pisar tus anotaciones previas.
- **Conventional Commits Nativo:** Valida la estructura básica del mensaje y lee los prefijos estándar (`feat:`, `fix:`, `!`) para determinar el salto de versión.
- **Control de Versión y Changelog Automatizados:** Al consolidar un commit válido, actualiza dinámicamente tu `project_info.json`, sincroniza la versión en el `Cargo.toml` si existe y añade la entrada correspondiente en `CHANGELOG.md`.

---

## Instalación

Para compilar y utilizar la herramienta de forma global en tu máquina:

```bash
cargo install --path .
```
