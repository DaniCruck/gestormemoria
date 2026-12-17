//! Visualización gráfica del mapa de memoria en terminal: barras de colores (ANSI)
//! que muestran la evolución de las particiones instante a instante.

use crate::modelo::{MEMORIA_TOTAL, Particion};
use crate::simulador::{Resultado, TipoEvento};
use std::fmt::Write as _;

/// Ancho de la barra en terminal: 40 celdas -> 50 unidades por celda.
const CELDAS: u32 = 40;
const UNIDADES_POR_CELDA: u32 = MEMORIA_TOTAL / CELDAS;

/// Colores de fondo ANSI-256 asignados a cada proceso.
const PALETA: [u8; 10] = [33, 166, 35, 161, 98, 178, 37, 132, 70, 130];

/// Índice de color estable para cada proceso (por orden de primera aparición).
struct Colores {
    nombres: Vec<String>,
}

impl Colores {
    fn new(resultado: &Resultado) -> Self {
        let mut nombres: Vec<String> = Vec::new();
        for e in &resultado.estadisticas {
            if !nombres.contains(&e.nombre) {
                nombres.push(e.nombre.clone());
            }
        }
        Colores { nombres }
    }

    fn indice(&self, nombre: &str) -> usize {
        self.nombres.iter().position(|n| n == nombre).unwrap_or(0) % PALETA.len()
    }
}

fn usar_color() -> bool {
    std::env::var_os("NO_COLOR").is_none()
}

/// Centra `texto` en `ancho` caracteres rellenando con `relleno`, recortando si no cabe.
fn centrar(texto: &str, ancho: usize, relleno: char) -> String {
    let texto: String = texto.chars().take(ancho).collect();
    let n = texto.chars().count();
    let izq = (ancho - n) / 2;
    let der = ancho - n - izq;
    format!("{}{}{}", relleno.to_string().repeat(izq), texto, relleno.to_string().repeat(der))
}

fn barra(particiones: &[Particion], colores: &Colores, color: bool) -> String {
    let mut s = String::new();
    for p in particiones {
        let ancho = (p.tamano / UNIDADES_POR_CELDA) as usize;
        if p.es_libre() {
            if color {
                let _ = write!(s, "\x1b[48;5;236m\x1b[38;5;244m{}\x1b[0m", centrar("", ancho, '░'));
            } else {
                s.push_str(&centrar("", ancho, '.'));
            }
        } else {
            let nombre = p.etiqueta();
            if color {
                let c = PALETA[colores.indice(nombre)];
                let _ = write!(s, "\x1b[48;5;{c}m\x1b[1;97m{}\x1b[0m", centrar(nombre, ancho, ' '));
            } else {
                // Sin color delimitamos cada partición con '|' para distinguir procesos contiguos.
                let interior = centrar(nombre, ancho.saturating_sub(1), '#');
                let _ = write!(s, "|{interior}");
            }
        }
    }
    s
}

fn regla() -> String {
    // Marcas cada 500 unidades = cada 10 celdas.
    let mut s = String::new();
    for marca in (0..=MEMORIA_TOTAL).step_by(500) {
        let col = (marca / UNIDADES_POR_CELDA) as usize;
        while s.chars().count() < col {
            s.push(' ');
        }
        s.push_str(&marca.to_string());
    }
    s
}

/// Imprime por pantalla la evolución del mapa de memoria instante a instante.
pub fn mostrar_terminal(resultado: &Resultado) {
    let color = usar_color();
    let colores = Colores::new(resultado);
    let sangria = "        ";

    println!("\nAlgoritmo: {}", resultado.algoritmo.nombre());
    println!("Cada celda = {UNIDADES_POR_CELDA} unidades de memoria\n");
    println!("{sangria}{}", regla());

    for inst in &resultado.instantaneas {
        let eventos: Vec<String> = inst
            .eventos
            .iter()
            .map(|e| match e.tipo {
                TipoEvento::Entrada => format!("+{}@{}", e.proceso, e.inicio),
                TipoEvento::Salida => format!("-{}", e.proceso),
            })
            .collect();
        let cola = if inst.cola.is_empty() {
            String::new()
        } else {
            format!("  cola: [{}]", inst.cola.join(", "))
        };
        println!(
            "t={:<5} {}  {}{}",
            inst.instante,
            barra(&inst.particiones, &colores, color),
            eventos.join(" "),
            cola
        );
    }

    if !resultado.estadisticas.is_empty() {
        println!("\n{:<10} {:>8} {:>8} {:>8} {:>8} {:>8}", "Proceso", "Llegada", "Memoria", "Entrada", "Salida", "Espera");
        for e in &resultado.estadisticas {
            println!(
                "{:<10} {:>8} {:>8} {:>8} {:>8} {:>8}",
                e.nombre, e.llegada, e.memoria_asignada, e.entrada, e.salida, e.espera()
            );
        }
        let n = resultado.estadisticas.len() as f64;
        let media: f64 = resultado.estadisticas.iter().map(|e| e.espera() as f64).sum::<f64>() / n;
        println!("Espera media: {media:.2}");
    }
    for (nombre, motivo) in &resultado.rechazados {
        println!("AVISO: {nombre} rechazado ({motivo})");
    }
}
