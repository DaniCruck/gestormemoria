//! Algoritmos de selección de hueco para particiones dinámicas.

use crate::modelo::Particion;
use std::cmp::Reverse;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Algoritmo {
    /// Best fit: el hueco libre más pequeño en el que quepa el proceso.
    MejorHueco,
    /// Worst fit: el hueco libre más grande.
    PeorHueco,
}

impl Algoritmo {
    pub fn nombre(self) -> &'static str {
        match self {
            Algoritmo::MejorHueco => "Mejor hueco (best fit)",
            Algoritmo::PeorHueco => "Peor hueco (worst fit)",
        }
    }

    /// Devuelve el índice (en `particiones`) del hueco elegido para alojar `tamano`
    /// unidades, o `None` si ningún hueco es suficientemente grande.
    ///
    /// En caso de empate entre huecos del mismo tamaño se elige el de dirección más baja.
    pub fn elegir_hueco(self, particiones: &[Particion], tamano: u32) -> Option<usize> {
        let candidatos = particiones
            .iter()
            .enumerate()
            .filter(|(_, p)| p.es_libre() && p.tamano >= tamano);

        let elegido = match self {
            // min_by_key devuelve el primero de los mínimos -> dirección más baja.
            Algoritmo::MejorHueco => candidatos.min_by_key(|(_, p)| p.tamano),
            // max_by_key devuelve el último de los máximos, así que desempatamos
            // con el índice invertido para quedarnos con la dirección más baja.
            Algoritmo::PeorHueco => candidatos.max_by_key(|(i, p)| (p.tamano, Reverse(*i))),
        };
        elegido.map(|(i, _)| i)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modelo::Estado;

    fn ocupada(inicio: u32, tamano: u32) -> Particion {
        Particion {
            inicio,
            tamano,
            estado: Estado::Ocupada { proceso: "X".into(), tiempo_restante: 1 },
        }
    }

    /// [0 h 300] [300 X 100] [400 h 800] [1200 X 100] [1300 h 500] [1800 X 200]
    fn mapa() -> Vec<Particion> {
        vec![
            Particion::hueco(0, 300),
            ocupada(300, 100),
            Particion::hueco(400, 800),
            ocupada(1200, 100),
            Particion::hueco(1300, 500),
            ocupada(1800, 200),
        ]
    }

    #[test]
    fn mejor_hueco_elige_el_mas_ajustado() {
        let m = mapa();
        assert_eq!(Algoritmo::MejorHueco.elegir_hueco(&m, 200), Some(0));
        assert_eq!(Algoritmo::MejorHueco.elegir_hueco(&m, 400), Some(4));
        assert_eq!(Algoritmo::MejorHueco.elegir_hueco(&m, 600), Some(2));
        assert_eq!(Algoritmo::MejorHueco.elegir_hueco(&m, 900), None);
    }

    #[test]
    fn peor_hueco_elige_el_mayor() {
        let m = mapa();
        assert_eq!(Algoritmo::PeorHueco.elegir_hueco(&m, 100), Some(2));
        assert_eq!(Algoritmo::PeorHueco.elegir_hueco(&m, 800), Some(2));
        assert_eq!(Algoritmo::PeorHueco.elegir_hueco(&m, 900), None);
    }

    #[test]
    fn empates_eligen_direccion_mas_baja() {
        let m = vec![Particion::hueco(0, 500), ocupada(500, 1000), Particion::hueco(1500, 500)];
        assert_eq!(Algoritmo::MejorHueco.elegir_hueco(&m, 100), Some(0));
        assert_eq!(Algoritmo::PeorHueco.elegir_hueco(&m, 100), Some(0));
    }
}
