//! Mapa de memoria: lista ordenada de particiones contiguas que cubre las 2000 unidades.

use crate::algoritmo::Algoritmo;
use crate::modelo::{Estado, MEMORIA_TOTAL, Particion};

/// Proceso que acaba de terminar y la partición que ocupaba.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Liberacion {
    pub proceso: String,
    pub inicio: u32,
    pub tamano: u32,
}

/// La memoria se representa como un `Vec<Particion>` ordenado por dirección de inicio.
/// Invariantes (ver `comprobar_invariantes`):
///  * las particiones son contiguas y empiezan en 0,
///  * la suma de tamaños es `MEMORIA_TOTAL`,
///  * nunca hay dos huecos adyacentes (siempre se fusionan).
#[derive(Debug, Clone)]
pub struct Memoria {
    particiones: Vec<Particion>,
}

impl Default for Memoria {
    fn default() -> Self {
        Self::new()
    }
}

impl Memoria {
    pub fn new() -> Self {
        Memoria { particiones: vec![Particion::hueco(0, MEMORIA_TOTAL)] }
    }

    pub fn particiones(&self) -> &[Particion] {
        &self.particiones
    }

    pub fn esta_vacia(&self) -> bool {
        self.particiones.iter().all(Particion::es_libre)
    }

    /// Intenta alojar un proceso de `tamano` unidades (ya redondeado) usando `algoritmo`.
    /// Devuelve la dirección de inicio asignada o `None` si no cabe en ningún hueco.
    pub fn asignar(
        &mut self,
        proceso: &str,
        tamano: u32,
        duracion: u32,
        algoritmo: Algoritmo,
    ) -> Option<u32> {
        let idx = algoritmo.elegir_hueco(&self.particiones, tamano)?;
        let hueco = &mut self.particiones[idx];
        let inicio = hueco.inicio;
        let sobrante = hueco.tamano - tamano;

        hueco.tamano = tamano;
        hueco.estado = Estado::Ocupada {
            proceso: proceso.to_string(),
            tiempo_restante: duracion,
        };
        // El proceso ocupa la parte baja del hueco; lo que sobra queda como hueco detrás.
        if sobrante > 0 {
            self.particiones.insert(idx + 1, Particion::hueco(inicio + tamano, sobrante));
        }
        Some(inicio)
    }

    /// Avanza el reloj un tick: decrementa el tiempo restante de cada proceso en memoria
    /// y libera (fusionando huecos) los que llegan a 0. Devuelve los procesos terminados.
    pub fn avanzar_tick(&mut self) -> Vec<Liberacion> {
        let mut terminados = Vec::new();
        for p in &mut self.particiones {
            if let Estado::Ocupada { proceso, tiempo_restante } = &mut p.estado {
                *tiempo_restante = tiempo_restante.saturating_sub(1);
                if *tiempo_restante == 0 {
                    terminados.push(Liberacion {
                        proceso: proceso.clone(),
                        inicio: p.inicio,
                        tamano: p.tamano,
                    });
                }
            }
        }
        for t in &terminados {
            self.liberar(&t.proceso);
        }
        terminados
    }

    /// Libera la partición del proceso indicado y la fusiona con los huecos
    /// adyacentes (anterior y/o posterior). Devuelve `false` si el proceso no estaba.
    pub fn liberar(&mut self, proceso: &str) -> bool {
        let Some(mut idx) = self.particiones.iter().position(|p| p.etiqueta() == proceso && !p.es_libre())
        else {
            return false;
        };
        self.particiones[idx].estado = Estado::Libre;

        // Fusión con el hueco posterior.
        if idx + 1 < self.particiones.len() && self.particiones[idx + 1].es_libre() {
            let siguiente = self.particiones.remove(idx + 1);
            self.particiones[idx].tamano += siguiente.tamano;
        }
        // Fusión con el hueco anterior.
        if idx > 0 && self.particiones[idx - 1].es_libre() {
            let actual = self.particiones.remove(idx);
            idx -= 1;
            self.particiones[idx].tamano += actual.tamano;
        }
        true
    }

    /// Tamaño del mayor hueco disponible.
    pub fn hueco_maximo(&self) -> u32 {
        self.particiones.iter().filter(|p| p.es_libre()).map(|p| p.tamano).max().unwrap_or(0)
    }

    /// Memoria libre total (suma de todos los huecos).
    pub fn memoria_libre(&self) -> u32 {
        self.particiones.iter().filter(|p| p.es_libre()).map(|p| p.tamano).sum()
    }

    /// Verifica las invariantes del mapa de memoria.
    pub fn comprobar_invariantes(&self) -> Result<(), String> {
        comprobar_mapa(&self.particiones)
    }
}

/// Verifica que un mapa de particiones es válido: contiguo desde 0, suma 2000
/// y sin huecos adyacentes sin fusionar.
pub fn comprobar_mapa(particiones: &[Particion]) -> Result<(), String> {
    let mut esperado = 0;
    for (i, p) in particiones.iter().enumerate() {
        if p.inicio != esperado {
            return Err(format!("partición {i} empieza en {} y se esperaba {esperado}", p.inicio));
        }
        if p.tamano == 0 {
            return Err(format!("partición {i} con tamaño 0"));
        }
        if i > 0 && p.es_libre() && particiones[i - 1].es_libre() {
            return Err(format!("huecos adyacentes sin fusionar en la dirección {}", p.inicio));
        }
        esperado = p.fin();
    }
    if esperado != MEMORIA_TOTAL {
        return Err(format!("la suma de tamaños es {esperado} y debería ser {MEMORIA_TOTAL}"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn etiquetas(m: &Memoria) -> Vec<(u32, String, u32)> {
        m.particiones()
            .iter()
            .map(|p| (p.inicio, p.etiqueta().to_string(), p.tamano))
            .collect()
    }

    #[test]
    fn asignacion_divide_el_hueco() {
        let mut m = Memoria::new();
        assert_eq!(m.asignar("P1", 300, 4, Algoritmo::MejorHueco), Some(0));
        assert_eq!(m.asignar("P2", 200, 3, Algoritmo::MejorHueco), Some(300));
        assert_eq!(
            etiquetas(&m),
            vec![(0, "P1".into(), 300), (300, "P2".into(), 200), (500, "hueco".into(), 1500)]
        );
        m.comprobar_invariantes().unwrap();
    }

    #[test]
    fn asignacion_exacta_no_deja_hueco_vacio() {
        let mut m = Memoria::new();
        assert_eq!(m.asignar("P1", 2000, 1, Algoritmo::PeorHueco), Some(0));
        assert_eq!(m.particiones().len(), 1);
        assert_eq!(m.asignar("P2", 100, 1, Algoritmo::PeorHueco), None);
        m.comprobar_invariantes().unwrap();
    }

    #[test]
    fn fusion_de_tres_huecos() {
        let mut m = Memoria::new();
        m.asignar("A", 500, 9, Algoritmo::MejorHueco);
        m.asignar("B", 500, 9, Algoritmo::MejorHueco);
        m.asignar("C", 500, 9, Algoritmo::MejorHueco);
        m.asignar("D", 500, 9, Algoritmo::MejorHueco);
        assert!(m.liberar("A"));
        assert!(m.liberar("C"));
        m.comprobar_invariantes().unwrap();
        // Al liberar B, los huecos A, B y C se fusionan en uno solo.
        assert!(m.liberar("B"));
        assert_eq!(etiquetas(&m), vec![(0, "hueco".into(), 1500), (1500, "D".into(), 500)]);
        m.comprobar_invariantes().unwrap();
        assert!(m.liberar("D"));
        assert_eq!(etiquetas(&m), vec![(0, "hueco".into(), 2000)]);
    }

    #[test]
    fn tick_libera_procesos_terminados() {
        let mut m = Memoria::new();
        m.asignar("P1", 300, 1, Algoritmo::MejorHueco);
        m.asignar("P2", 200, 2, Algoritmo::MejorHueco);
        let t = m.avanzar_tick();
        assert_eq!(t, vec![Liberacion { proceso: "P1".into(), inicio: 0, tamano: 300 }]);
        let t = m.avanzar_tick();
        assert_eq!(t.len(), 1);
        assert!(m.esta_vacia());
        m.comprobar_invariantes().unwrap();
    }
}
