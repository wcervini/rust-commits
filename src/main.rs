use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use chrono::Local;

#[derive(Serialize, Deserialize, Debug)]
struct ProjectInfo {
    name: String,
    version: String,
    author: String,
    email: String,
    license: String,
    description: String,
}

fn main() {
    let args: Vec<String> = env::args().collect();

    // Buscar la raíz de Git antes de operar
    let root_path = find_git_root().expect("No se pudo encontrar la raíz del repositorio Git (asegúrate de que exista una carpeta .git)");
    env::set_current_dir(&root_path).expect("No se pudo cambiar al directorio raíz del proyecto");

    let commit_draw_path = ".messajes";
    let project_info_path = "project_info.json";

    // Si no se pasan argumentos (o se pide ayuda), se muestra el menú de ayuda de forma predeterminada
    if args.len() < 2 || args.iter().any(|arg| arg == "--help" || arg == "-h") {
        print_help();
        return;
    }

    let subcommand = args[1].as_str();

    match subcommand {
        "init" => {
            inicializar_archivos(project_info_path);
        }
        "mess" | "message" => {
            ejecutar_message_flow(commit_draw_path);
        }
        "co" => {
            if !Path::new(project_info_path).exists() {
                println!("Error: No se encuentra '{}'. Ejecuta primero 'rust-commits init'.", project_info_path);
                return;
            }
            ejecutar_commit_flow(commit_draw_path, project_info_path);
        }
        "push" => {
            ejecutar_git_push();
        }
        "changelog" => {
            if !Path::new(project_info_path).exists() {
                println!("Error: No se encuentra '{}' para determinar la versión.", project_info_path);
                return;
            }
            forzar_actualizacion_changelog(project_info_path);
        }
        _ => {
            println!("Comando no reconocido: '{}'", subcommand);
            print_help();
        }
    }
}

// Lógica para 'mess' o 'message': Prepara y añade información a .messajes de forma automática
fn ejecutar_message_flow(commit_draw_path: &str) {
    let stat_output = Command::new("git")
        .args(&["diff", "--staged", "--stat"])
        .output()
        .expect("Fallo al obtener git diff --stat");
    let stat_str = String::from_utf8_lossy(&stat_output.stdout);

    if stat_str.trim().is_empty() {
        println!("No hay cambios en el stage para procesar (usa 'git add' primero).");
        return;
    }

    let existe_borrador = Path::new(commit_draw_path).exists();
    let contenido_borrador = if existe_borrador {
        fs::read_to_string(commit_draw_path).unwrap_or_default()
    } else {
        String::new()
    };

    if contenido_borrador.trim().is_empty() {
        generar_plantilla_borrador(commit_draw_path, &stat_str, false);
    } else {
        println!("Actualizando de forma automática el archivo '{}' con los nuevos cambios del stage...", commit_draw_path);
        generar_plantilla_borrador(commit_draw_path, &stat_str, true);
    }
}

// Lógica para 'co': Solo se encarga de ejecutar el commit si el archivo ya fue redactado
fn ejecutar_commit_flow(commit_draw_path: &str, project_info_path: &str) {
    if !Path::new(commit_draw_path).exists() {
        println!("El archivo '{}' no existe. Ejecuta primero 'rust-commits mess' para prepararlo.", commit_draw_path);
        return;
    }

    let contenido_borrador = fs::read_to_string(commit_draw_path).unwrap_or_default();

    // Comprobar si tiene líneas que no sean comentarios (#) ni la ayuda inicial de tipo
    let tiene_mensaje_usuario = contenido_borrador
        .lines()
        .any(|line| !line.trim().is_empty() && !line.trim().starts_with('#') && !line.trim().starts_with("<tipo>"));

    if !tiene_mensaje_usuario {
        println!("Error: No has redactado el mensaje de commit todavía.");
        println!("Por favor, abre '{}', escribe tu mensaje en la primera línea, guárdalo y vuelve a ejecutar 'rust-commits co'.", commit_draw_path);
        return;
    }

    // Limpiar comentarios para el mensaje final
    let commit_content = contenido_borrador
        .lines()
        .filter(|line| !line.trim().starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string();

    let status = Command::new("git")
        .args(&["commit", "-m", &commit_content])
        .status()
        .expect("Fallo al ejecutar git commit");

    if status.success() {
        println!("Commit realizado con éxito: {}", commit_content);
        
        // Vaciamos el archivo para dejarlo listo para el próximo commit
        fs::write(commit_draw_path, "").expect("No se pudo blanquear el archivo borrador");
        println!("Archivo '{}' blanqueado correctamente.", commit_draw_path);

        handle_version_and_changelog(&commit_content, project_info_path);
    } else {
        eprintln!("Error al ejecutar el commit en Git.");
    }
}

fn generar_plantilla_borrador(commit_draw_path: &str, stat_str: &str, anexar: bool) {
    let diff_output = Command::new("git")
        .args(&["diff", "--staged"])
        .output()
        .expect("Fallo al obtener git diff");
    let diff_str = String::from_utf8_lossy(&diff_output.stdout);

    let mut nuevos_comentarios = String::new();
    
    if anexar {
        nuevos_comentarios.push_str("\n\n# --- CAMBIOS NUEVOS DETECTADOS (ANEXADO AUTOMÁTICO) ---\n");
    } else {
        nuevos_comentarios.push_str("<tipo>(<scope>): <descripcion>\n\n[cuerpo opcional]\n\n[footer opcional]\n\n");
        nuevos_comentarios.push_str("# --- ESTÁNDAR CONVENTIONAL COMMITS ---\n");
        nuevos_comentarios.push_str("# <tipo>(<scope>): <descripcion>\n#\n");
        nuevos_comentarios.push_str("# TIPOS:\n");
        nuevos_comentarios.push_str("#   feat:     Nueva característica (corresponde a MINOR en SemVer)\n");
        nuevos_comentarios.push_str("#   fix:      Corrección de un error (corresponde a PATCH en SemVer)\n");
        nuevos_comentarios.push_str("#   docs:     Cambios en documentación\n");
        nuevos_comentarios.push_str("#   style:    Formato (espacios, comas, etc; sin cambios en lógica)\n");
        nuevos_comentarios.push_str("#   refactor: Cambio de código que ni corrige un error ni añade una característica\n");
        nuevos_comentarios.push_str("#   perf:     Cambio de código que mejora el rendimiento\n");
        nuevos_comentarios.push_str("#   test:     Añadir tests faltantes o corregir existentes\n");
        nuevos_comentarios.push_str("#   chore:    Cambios en el proceso de construcción o herramientas auxiliares\n#\n");
        nuevos_comentarios.push_str("# BREAKING CHANGE:\n");
        nuevos_comentarios.push_str("#   Añadir '!' tras el tipo o 'BREAKING CHANGE:' para aumentar el número MAJOR\n#\n");
    }

    nuevos_comentarios.push_str("# RESUMEN DE CAMBIOS STAGED:\n");
    nuevos_comentarios.push_str(&stat_str.lines().map(|l| format!("# {}", l)).collect::<Vec<_>>().join("\n"));

    nuevos_comentarios.push_str("\n\n# DETALLE DE CAMBIOS DE LOS ARCHIVOS:\n");
    nuevos_comentarios.push_str(&diff_str.lines().map(|l| format!("# {}", l)).collect::<Vec<_>>().join("\n"));

    if anexar {
        let mut contenido_actual = fs::read_to_string(commit_draw_path).unwrap_or_default();
        contenido_actual.push_str(&nuevos_comentarios);
        fs::write(commit_draw_path, contenido_actual).expect("No se pudo anexar la información en el borrador");
        println!("Información del stage anexada con éxito al final de '.messajes'.");
    } else {
        fs::write(commit_draw_path, nuevos_comentarios).expect("No se pudo escribir en el archivo borrador");
        println!("Archivo '.messajes' preparado en la raíz del proyecto.");
        println!("Escribe tu mensaje en la primera línea de '.messajes' antes de lanzar el comando 'co'.");
    }
}

fn ejecutar_git_push() {
    println!("Subiendo cambios al repositorio remoto...");
    let status = Command::new("git")
        .arg("push")
        .status()
        .expect("Fallo al ejecutar git push");

    if status.success() {
        println!("🚀 Push completado de forma exitosa.");
    } else {
        eprintln!("❌ Error al ejecutar git push.");
    }
}

fn forzar_actualizacion_changelog(info_path: &str) {
    let output = Command::new("git")
        .args(&["log", "-1", "--pretty=%B"])
        .output()
        .expect("Fallo al obtener el último commit");

    let last_commit_msg = String::from_utf8_lossy(&output.stdout).trim().to_string();

    if last_commit_msg.is_empty() {
        println!("No se detectó ningún commit previo en este repositorio.");
        return;
    }

    println!("Actualizando Changelog basándose en el último commit existente...");
    handle_version_and_changelog(&last_commit_msg, info_path);
}

// NUEVA LOGICA: Inicializa los archivos leyendo el author y email desde las globales de git
fn inicializar_archivos(info_path: &str) {
    if !Path::new(info_path).exists() {
        // Consultar user.name global de Git
        let git_name_output = Command::new("git")
            .args(&["config", "--global", "user.name"])
            .output()
            .ok();
        
        // Consultar user.email global de Git
        let git_email_output = Command::new("git")
            .args(&["config", "--global", "user.email"])
            .output()
            .ok();

        let author_name = git_name_output
            .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "Autor".to_string());

        let author_email = git_email_output
            .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "autor@example.com".to_string());

        // Usar el nombre del directorio actual como nombre por defecto del proyecto
        let project_name = env::current_dir()
            .ok()
            .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_string()))
            .unwrap_or_else(|| "mi-proyecto".to_string());

        let default_info = ProjectInfo {
            name: project_name,
            version: "0.1.0".to_string(),
            author: author_name,
            email: author_email,
            license: "MIT".to_string(),
            description: "Proyecto automatizado con rust-commits".to_string(),
        };

        let json_content = serde_json::to_string_pretty(&default_info).expect("Error al serializar JSON");
        fs::write(info_path, json_content).expect("No se pudo crear project_info.json");
        println!("✅ Archivo 'project_info.json' creado con tus datos globales de Git.");
    }

    let changelog_path = "CHANGELOG.md";
    if !Path::new(changelog_path).exists() {
        fs::write(changelog_path, "# Changelog\n\nTodos los cambios notables serán documentados aquí.\n").expect("No se pudo crear CHANGELOG.md");
        println!("✅ Archivo 'CHANGELOG.md' creado.");
    }
}

fn print_help() {
    println!("RUST-COMMITS - Herramienta de Automatización de Commits y Ciclo de Trabajo");
    println!("\nUSO:");
    println!("  cargo run -- <comando>    (O 'rust-commits <comando>' si está instalado globalmente)");
    println!("\nCOMANDOS:");
    println!("  init           - Crea los archivos project_info.json y CHANGELOG.md si no existen.");
    println!("                   Lee automáticamente tu configuración global de Git para rellenar autor y email.");
    println!("  mess / message - Lee los archivos en el stage de Git y los vuelca en '.messajes'.");
    println!("                   Si ya tiene contenido, le anexa los nuevos cambios al final de forma automática.");
    println!("  co             - Realiza el commit definitivo leyendo el archivo '.messajes':");
    println!("                   • Si está vacío o no has redactado tu mensaje, detiene la ejecución.");
    println!("                   • Si tiene texto válido, ejecuta el commit, blanquea el archivo y actualiza versiones.");
    println!("  push           - Ejecuta de forma directa 'git push' hacia tu repositorio remoto.");
    println!("  changelog      - Analiza el último commit manual para forzar la actualización de SemVer y Changelog.");
    println!("  -h, --help     - Muestra este menú de ayuda.");
}

fn find_git_root() -> Option<PathBuf> {
    let mut curr_dir = env::current_dir().ok()?;
    loop {
        if curr_dir.join(".git").is_dir() {
            return Some(curr_dir);
        }
        if !curr_dir.pop() {
            break;
        }
    }
    None
}

fn handle_version_and_changelog(commit_msg: &str, info_path: &str) {
    let mut info: ProjectInfo = {
        let content = fs::read_to_string(info_path).expect("No se pudo leer project_info.json");
        serde_json::from_str(&content).expect("Error al parsear project_info.json")
    };

    let parts: Vec<&str> = info.version.split('.').collect();
    if parts.len() != 3 {
        eprintln!("Formato de versión inválido en project_info.json");
        return;
    }

    let mut major: u32 = parts[0].parse().unwrap_or(0);
    let mut minor: u32 = parts[1].parse().unwrap_or(0);
    let mut patch: u32 = parts[2].parse().unwrap_or(0);
    let mut updated = false;

    if commit_msg.contains("!") || commit_msg.contains("BREAKING CHANGE:") {
        major += 1;
        minor = 0;
        patch = 0;
        updated = true;
    } else if commit_msg.starts_with("feat:") || (commit_msg.contains("(") && commit_msg.starts_with("feat")) {
        minor += 1;
        patch = 0;
        updated = true;
    } else if commit_msg.starts_with("fix:") || (commit_msg.contains("(") && commit_msg.starts_with("fix")) {
        patch += 1;
        updated = true;
    }

    if updated {
        info.version = format!("{}.{}.{}", major, minor, patch);
        let new_info = serde_json::to_string_pretty(&info).expect("Error al serializar project_info.json");
        fs::write(info_path, new_info).expect("No se pudo actualizar project_info.json");
        
        if Path::new("Cargo.toml").exists() {
            update_cargo_toml(&info.version);
        }

        update_changelog(commit_msg, &info.version);
    } else {
        println!("El commit no requiere actualización de versión SemVer (no es feat, fix ni breaking change).");
    }
}

fn update_cargo_toml(new_version: &str) {
    let content = fs::read_to_string("Cargo.toml").expect("No se pudo leer Cargo.toml");
    let mut lines: Vec<String> = Vec::new();
    for line in content.lines() {
        if line.trim().starts_with("version =") {
            lines.push(format!("version = \"{}\"", new_version));
        } else {
            lines.push(line.to_string());
        }
    }
    fs::write("Cargo.toml", lines.join("\n")).expect("No se pudo actualizar Cargo.toml");
}

fn update_changelog(commit_msg: &str, version: &str) {
    let date = Local::now().format("%Y-%m-%d");
    let entry = format!("\n## [{}] - {}\n- {}\n", version, date, commit_msg);
    
    let mut content = fs::read_to_string("CHANGELOG.md").unwrap_or_else(|_| "# Changelog\n".to_string());
    content.push_str(&entry);
    fs::write("CHANGELOG.md", content).expect("No se pudo actualizar CHANGELOG.md");
    println!("📝 CHANGELOG.md y versión actualizados a v{}.", version);
}