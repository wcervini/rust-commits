use serde::{Deserialize, Serialize};
use std::fs;
use std::process::Command;
use std::path::Path;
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
    let commit_draw_path = ".git/COMMIT_DRAW";
    let project_info_path = "project_info.json";

    // Crear COMMIT_DRAW si no existe
    if !Path::new(commit_draw_path).exists() {
        fs::write(commit_draw_path, "").expect("No se pudo crear .git/COMMIT_DRAW");
    }

    let mut commit_content = fs::read_to_string(commit_draw_path)
        .expect("No se pudo leer .git/COMMIT_DRAW")
        .trim()
        .to_string();

    if commit_content.is_empty() {
        // Si está vacío, intentar pre-poblar con el diff
        let diff = Command::new("git")
            .args(&["diff", "--staged", "--stat"])
            .output()
            .expect("Fallo al obtener git diff");

        let diff_str = String::from_utf8_lossy(&diff.stdout);
        
        if diff_str.trim().is_empty() {
            println!("No hay cambios en el stage (usa 'git add').");
            return;
        }

        let template = format!(
            "<tipo>: <descripcion>\n\n# CAMBIOS DETECTADOS:\n{}",
            diff_str.lines().map(|l| format!("# {}", l)).collect::<Vec<_>>().join("\n")
        );

        fs::write(commit_draw_path, template).expect("No se pudo escribir en .git/COMMIT_DRAW");
        println!("COMMIT_DRAW ha sido pre-poblado con los cambios detectados.");
        println!("Por favor, edita .git/COMMIT_DRAW y vuelve a ejecutar.");
        return;
    }

    // Filtrar líneas de comentario (que empiezan con #)
    commit_content = commit_content
        .lines()
        .filter(|line| !line.trim().starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string();

    if commit_content.is_empty() {
        println!("El mensaje de commit está vacío tras filtrar comentarios.");
        return;
    }

    // Ejecutar commit
    let status = Command::new("git")
        .args(&["commit", "-m", &commit_content])
        .status()
        .expect("Fallo al ejecutar git commit");

    if status.success() {
        println!("Commit realizado con éxito: {}", commit_content);
        
        // Vaciar COMMIT_DRAW
        fs::write(commit_draw_path, "").expect("No se pudo vaciar .git/COMMIT_DRAW");

        // Gestionar versión y changelog
        handle_version_and_changelog(&commit_content, project_info_path);
    } else {
        eprintln!("Error al realizar el commit. ¿Hay cambios en el stage?");
    }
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

    let major: u32 = parts[0].parse().unwrap_or(0);
    let mut minor: u32 = parts[1].parse().unwrap_or(0);
    let mut patch: u32 = parts[2].parse().unwrap_or(0);
    let mut updated = false;

    if commit_msg.starts_with("feat:") {
        minor += 1;
        patch = 0;
        updated = true;
    } else if commit_msg.starts_with("fix:") {
        patch += 1;
        updated = true;
    }

    if updated {
        info.version = format!("{}.{}.{}", major, minor, patch);
        let new_info = serde_json::to_string_pretty(&info).expect("Error al serializar project_info.json");
        fs::write(info_path, new_info).expect("No se pudo actualizar project_info.json");
        
        // Actualizar Cargo.toml
        update_cargo_toml(&info.version);

        // Actualizar CHANGELOG.md
        update_changelog(commit_msg, &info.version);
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
}
