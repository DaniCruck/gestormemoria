//! Generación del fichero `particiones.txt`.
//!
//! Formato por línea:
//! `<instante> [<inicio_1> <estado_1> <tamaño_1>] ... [<inicio_n> <estado_n> <tamaño_n>]`

use crate::simulador::{Instantanea, Resultado};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

pub fn formatear_linea(inst: &Instantanea) -> String {
    let mut linea = inst.instante.to_string();
    for p in &inst.particiones {
        let _ = write!(linea, " [{} {} {}]", p.inicio, p.etiqueta(), p.tamano);
    }
    linea
}

pub fn formatear(resultado: &Resultado) -> String {
    let mut texto = String::new();
    for inst in &resultado.instantaneas {
        texto.push_str(&formatear_linea(inst));
        texto.push('\n');
    }
    texto
}

pub fn escribir(ruta: &Path, resultado: &Resultado) -> Result<(), String> {
    fs::write(ruta, formatear(resultado))
        .map_err(|e| format!("no se pudo escribir '{}': {e}", ruta.display()))
}
