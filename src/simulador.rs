//! Motor de simulación por instantes de tiempo (tick a tick).
//!
//! En cada instante `t`, en este orden:
//!  1. Avanza el reloj: los procesos en memoria consumen un tick y los que terminan
//!     se liberan (fusionando huecos adyacentes).
//!  2. Los procesos cuyo instante de llegada es `t` se añaden al final de la cola de espera.
//!  3. Se recorre la cola por orden de llegada y se carga en memoria todo proceso que
//!     quepa según el algoritmo elegido. Los que no caben siguen esperando, pero no
//!     bloquean a los que vienen detrás.
//!  4. Si ha habido algún evento (entrada o salida), se guarda una instantánea del mapa.
//!
//! Un proceso que entra en `t` con duración `d` sale en `t + d`.

use crate::algoritmo::Algoritmo;
use crate::memoria::Memoria;
use crate::modelo::{MEMORIA_TOTAL, Particion, Proceso};
use std::collections::VecDeque;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TipoEvento {
    Entrada,
    Salida,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evento {
    pub tipo: TipoEvento,
    pub proceso: String,
    pub inicio: u32,
    pub tamano: u32,
}

/// Estado de la memoria tras procesar los eventos de un instante.
#[derive(Debug, Clone)]
pub struct Instantanea {
    pub instante: u32,
    pub particiones: Vec<Particion>,
    pub eventos: Vec<Evento>,
    /// Procesos que siguen en la cola de espera al final del instante.
    pub cola: Vec<String>,
}

/// Estadísticas de un proceso a lo largo de la simulación.
#[derive(Debug, Clone)]
pub struct Estadistica {
    pub nombre: String,
    pub llegada: u32,
    pub memoria_asignada: u32,
    pub entrada: u32,
    pub salida: u32,
}

impl Estadistica {
    pub fn espera(&self) -> u32 {
        self.entrada - self.llegada
    }
}

#[derive(Debug, Clone)]
pub struct Resultado {
    pub algoritmo: Algoritmo,
    pub instantaneas: Vec<Instantanea>,
    pub estadisticas: Vec<Estadistica>,
    /// Procesos que nunca podrán ejecutarse (piden más memoria que la total) y motivo.
    pub rechazados: Vec<(String, String)>,
}

pub fn simular(procesos: &[Proceso], algoritmo: Algoritmo) -> Resultado {
    let mut rechazados = Vec::new();
    let mut validos: Vec<&Proceso> = Vec::new();
    for p in procesos {
        if p.memoria_asignada() > MEMORIA_TOTAL {
            rechazados.push((
                p.nombre.clone(),
                format!("pide {} unidades y la memoria total es {MEMORIA_TOTAL}", p.memoria),
            ));
        } else {
            validos.push(p);
        }
    }
    // Orden estable por instante de llegada: a igual llegada se respeta el orden del fichero.
    validos.sort_by_key(|p| p.llegada);
    let mut pendientes: VecDeque<&Proceso> = validos.into();

    let mut cola: Vec<&Proceso> = Vec::new();
    let mut memoria = Memoria::new();
    let mut instantaneas = Vec::new();
    let mut estadisticas: Vec<Estadistica> = Vec::new();
    let mut t: u32 = 0;

    loop {
        let mut eventos = Vec::new();

        // 1. Salidas.
        if t > 0 {
            for lib in memoria.avanzar_tick() {
                if let Some(e) = estadisticas.iter_mut().find(|e| e.nombre == lib.proceso) {
                    e.salida = t;
                }
                eventos.push(Evento {
                    tipo: TipoEvento::Salida,
                    proceso: lib.proceso,
                    inicio: lib.inicio,
                    tamano: lib.tamano,
                });
            }
        }

        // 2. Llegadas a la cola.
        while pendientes.front().is_some_and(|p| p.llegada <= t) {
            cola.push(pendientes.pop_front().unwrap());
        }

        // 3. Entradas en memoria desde la cola.
        let mut i = 0;
        while i < cola.len() {
            let p = cola[i];
            let tamano = p.memoria_asignada();
            if let Some(inicio) = memoria.asignar(&p.nombre, tamano, p.duracion, algoritmo) {
                eventos.push(Evento {
                    tipo: TipoEvento::Entrada,
                    proceso: p.nombre.clone(),
                    inicio,
                    tamano,
                });
                estadisticas.push(Estadistica {
                    nombre: p.nombre.clone(),
                    llegada: p.llegada,
                    memoria_asignada: tamano,
                    entrada: t,
                    salida: t + p.duracion,
                });
                cola.remove(i);
            } else {
                i += 1;
            }
        }

        debug_assert!(memoria.comprobar_invariantes().is_ok());

        // 4. Registro del instante.
        if !eventos.is_empty() {
            instantaneas.push(Instantanea {
                instante: t,
                particiones: memoria.particiones().to_vec(),
                eventos,
                cola: cola.iter().map(|p| p.nombre.clone()).collect(),
            });
        }

        if pendientes.is_empty() && cola.is_empty() && memoria.esta_vacia() {
            break;
        }

        // Si la memoria está vacía y no hay nadie esperando, saltamos directamente a la
        // siguiente llegada (no hay nada que simular en medio).
        t = match pendientes.front() {
            Some(p) if memoria.esta_vacia() && cola.is_empty() => p.llegada,
            _ => t + 1,
        };
    }

    Resultado { algoritmo, instantaneas, estadisticas, rechazados }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entrada::parsear;
    use crate::memoria::comprobar_mapa;

    fn resumen(r: &Resultado) -> Vec<String> {
        r.instantaneas.iter().map(crate::salida::formatear_linea).collect()
    }

    #[test]
    fn ejemplo_del_enunciado() {
        let p = parsear("P1 0 300 4\nP2 1 200 3").unwrap();
        let r = simular(&p, Algoritmo::MejorHueco);
        assert_eq!(
            resumen(&r),
            vec![
                "0 [0 P1 300] [300 hueco 1700]",
                "1 [0 P1 300] [300 P2 200] [500 hueco 1500]",
                "4 [0 hueco 2000]",
            ]
        );
    }

    #[test]
    fn redondea_y_usa_cola_de_espera() {
        // P2 no cabe hasta que P1 termina en t=3.
        let p = parsear("P1 0 1950 3\nP2 1 150 2").unwrap();
        let r = simular(&p, Algoritmo::PeorHueco);
        assert_eq!(
            resumen(&r),
            vec!["0 [0 P1 2000]", "3 [0 P2 200] [200 hueco 1800]", "5 [0 hueco 2000]"]
        );
        assert_eq!(r.instantaneas[0].cola, Vec::<String>::new());
        assert_eq!(r.estadisticas[1].espera(), 2);
    }

    #[test]
    fn mejor_y_peor_hueco_difieren() {
        // Tras t=2 quedan los huecos [0..400) y [600..1600): E (300) va al primero con
        // mejor hueco y al segundo con peor hueco.
        let txt = "A 0 400 2\nB 0 200 10\nC 0 1000 2\nD 0 400 10\nE 3 300 1";
        let p = parsear(txt).unwrap();
        let best = simular(&p, Algoritmo::MejorHueco);
        let worst = simular(&p, Algoritmo::PeorHueco);
        let entrada_e = |r: &Resultado| {
            r.instantaneas
                .iter()
                .flat_map(|i| &i.eventos)
                .find(|e| e.proceso == "E" && e.tipo == TipoEvento::Entrada)
                .unwrap()
                .inicio
        };
        assert_eq!(entrada_e(&best), 0);
        assert_eq!(entrada_e(&worst), 600);
    }

    #[test]
    fn rechaza_procesos_demasiado_grandes() {
        let p = parsear("P1 0 2500 3\nP2 0 100 1").unwrap();
        let r = simular(&p, Algoritmo::MejorHueco);
        assert_eq!(r.rechazados.len(), 1);
        assert_eq!(r.estadisticas.len(), 1);
    }

    #[test]
    fn todas_las_instantaneas_suman_2000() {
        let txt = "P1 0 700 5\nP2 0 450 3\nP3 1 900 4\nP4 2 300 2\nP5 3 1200 3\nP6 4 100 6\nP7 4 800 2";
        let p = parsear(txt).unwrap();
        for alg in [Algoritmo::MejorHueco, Algoritmo::PeorHueco] {
            let r = simular(&p, alg);
            for i in &r.instantaneas {
                comprobar_mapa(&i.particiones).unwrap();
            }
            assert_eq!(r.estadisticas.len(), 7);
        }
    }
}
