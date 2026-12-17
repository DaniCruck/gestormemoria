//! Punto de entrada: menú interactivo o modo directo por argumentos.
//!
//! Uso:
//!   gestormemoria                         -> menú interactivo (lee procesos.txt)
//!   gestormemoria <fichero>               -> menú interactivo con ese fichero
//!   gestormemoria <fichero> -a mejor|peor -> ejecuta directamente sin menú
//!
//! El resultado se guarda en `particiones.txt`.

use gestormemoria::{Algoritmo, entrada, salida, simular, visual};
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const FICHERO_SALIDA: &str = "particiones.txt";

fn ejecutar(fichero: &Path, algoritmo: Algoritmo) -> Result<(), String> {
    let procesos = entrada::leer_procesos(fichero)?;
    let resultado = simular(&procesos, algoritmo);

    visual::mostrar_terminal(&resultado);
    salida::escribir(Path::new(FICHERO_SALIDA), &resultado)?;

    println!("\nSalida guardada en '{FICHERO_SALIDA}' ({} líneas).", resultado.instantaneas.len());
    Ok(())
}

fn leer_linea(prompt: &str) -> Option<String> {
    print!("{prompt}");
    io::stdout().flush().ok();
    let mut s = String::new();
    match io::stdin().lock().read_line(&mut s) {
        Ok(0) | Err(_) => None, // EOF
        Ok(_) => Some(s.trim().to_string()),
    }
}

fn menu(mut fichero: PathBuf) {
    loop {
        println!("\n==============================================");
        println!("   GESTOR DE MEMORIA - particiones dinámicas");
        println!("==============================================");
        println!(" Fichero de entrada: {}", fichero.display());
        println!(" 1) Mejor hueco (best fit)");
        println!(" 2) Peor hueco (worst fit)");
        println!(" 3) Cambiar fichero de entrada");
        println!(" 0) Salir");
        let Some(opcion) = leer_linea("Opción: ") else { return };

        let algoritmo = match opcion.as_str() {
            "1" => Algoritmo::MejorHueco,
            "2" => Algoritmo::PeorHueco,
            "3" => {
                if let Some(nuevo) = leer_linea("Ruta del fichero: ").filter(|s| !s.is_empty()) {
                    fichero = PathBuf::from(nuevo);
                }
                continue;
            }
            "0" | "q" | "salir" => return,
            _ => {
                println!("Opción no válida.");
                continue;
            }
        };
        if let Err(e) = ejecutar(&fichero, algoritmo) {
            eprintln!("Error: {e}");
        }
    }
}

fn parsear_algoritmo(s: &str) -> Option<Algoritmo> {
    match s.to_lowercase().as_str() {
        "mejor" | "best" | "1" => Some(Algoritmo::MejorHueco),
        "peor" | "worst" | "2" => Some(Algoritmo::PeorHueco),
        _ => None,
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut fichero = PathBuf::from("procesos.txt");
    let mut algoritmo = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                println!("Uso: gestormemoria [FICHERO] [-a mejor|peor]");
                return ExitCode::SUCCESS;
            }
            "-a" | "--algoritmo" => {
                i += 1;
                match args.get(i).and_then(|s| parsear_algoritmo(s)) {
                    Some(a) => algoritmo = Some(a),
                    None => {
                        eprintln!("Error: -a necesita 'mejor' o 'peor'");
                        return ExitCode::FAILURE;
                    }
                }
            }
            otro => fichero = PathBuf::from(otro),
        }
        i += 1;
    }

    match algoritmo {
        Some(a) => match ejecutar(&fichero, a) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("Error: {e}");
                ExitCode::FAILURE
            }
        },
        None => {
            menu(fichero);
            ExitCode::SUCCESS
        }
    }
}
