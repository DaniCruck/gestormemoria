//! gestormemoria: simulador de gestión de memoria con asignación contigua
//! y particiones dinámicas (mejor hueco / peor hueco).

pub mod algoritmo;
pub mod entrada;
pub mod memoria;
pub mod modelo;
pub mod salida;
pub mod simulador;
pub mod visual;

pub use algoritmo::Algoritmo;
pub use simulador::{Resultado, simular};
