//! Lectura y validación del fichero de procesos.
//!
//! Formato: una línea por proceso, campos separados por espacios:
//! `<Proceso> <Instante_llegada> <Memoria_requerida> <Tiempo_de_ejecución>`
//! Se ignoran las líneas vacías y las que empiezan por `#` (comentarios).

use crate::modelo::Proceso;
use std::collections::HashSet;
use std::fs;
use std::path::Path;

pub fn leer_procesos(ruta: &Path) -> Result<Vec<Proceso>, String> {
    let texto = fs::read_to_string(ruta)
        .map_err(|e| format!("no se pudo leer '{}': {e}", ruta.display()))?;
    parsear(&texto)
}

pub fn parsear(texto: &str) -> Result<Vec<Proceso>, String> {
    let mut procesos = Vec::new();
    let mut nombres = HashSet::new();

    for (n, linea) in texto.lines().enumerate() {
        let num = n + 1;
        let linea = linea.trim();
        if linea.is_empty() || linea.starts_with('#') {
            continue;
        }
        let campos: Vec<&str> = linea.split_whitespace().collect();
        if campos.len() != 4 {
            return Err(format!(
                "línea {num}: se esperaban 4 campos (proceso llegada memoria duración) y hay {}",
                campos.len()
            ));
        }
        let numero = |i: usize, que: &str| -> Result<u32, String> {
            campos[i]
                .parse::<u32>()
                .map_err(|_| format!("línea {num}: {que} '{}' no es un entero no negativo", campos[i]))
        };
        let proceso = Proceso {
            nombre: campos[0].to_string(),
            llegada: numero(1, "el instante de llegada")?,
            memoria: numero(2, "la memoria requerida")?,
            duracion: numero(3, "el tiempo de ejecución")?,
        };
        if proceso.nombre == "hueco" {
            return Err(format!("línea {num}: 'hueco' es una palabra reservada"));
        }
        if proceso.memoria == 0 {
            return Err(format!("línea {num}: la memoria requerida debe ser mayor que 0"));
        }
        if proceso.duracion == 0 {
            return Err(format!("línea {num}: el tiempo de ejecución debe ser mayor que 0"));
        }
        if !nombres.insert(proceso.nombre.clone()) {
            return Err(format!("línea {num}: el proceso '{}' está repetido", proceso.nombre));
        }
        procesos.push(proceso);
    }

    if procesos.is_empty() {
        return Err("el fichero no contiene ningún proceso".into());
    }
    Ok(procesos)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parsea_ejemplo() {
        let p = parsear("# comentario\nP1 0 300 4\n\n  P2 1 200 3  \n").unwrap();
        assert_eq!(p.len(), 2);
        assert_eq!(p[1], Proceso { nombre: "P2".into(), llegada: 1, memoria: 200, duracion: 3 });
    }

    #[test]
    fn errores_de_formato() {
        assert!(parsear("P1 0 300").unwrap_err().contains("línea 1"));
        assert!(parsear("P1 0 abc 3").is_err());
        assert!(parsear("P1 0 -5 3").is_err());
        assert!(parsear("P1 0 0 3").is_err());
        assert!(parsear("P1 0 100 0").is_err());
        assert!(parsear("P1 0 100 1\nP1 2 100 1").unwrap_err().contains("repetido"));
        assert!(parsear("hueco 0 100 1").is_err());
        assert!(parsear("\n# nada\n").is_err());
    }
}
