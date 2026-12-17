//! Ejecuta todos los ficheros de `pruebas/` con ambos algoritmos y verifica que
//! cada línea de salida es un mapa válido que suma 2000.

use gestormemoria::memoria::comprobar_mapa;
use gestormemoria::modelo::MEMORIA_TOTAL;
use gestormemoria::{Algoritmo, entrada, salida, simular};
use std::fs;

#[test]
fn todas_las_pruebas_producen_mapas_validos() {
    let mut ficheros: Vec<_> = fs::read_dir("pruebas")
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "txt"))
        .collect();
    ficheros.push("procesos.txt".into());
    assert!(ficheros.len() > 1);

    for f in &ficheros {
        let procesos = entrada::leer_procesos(f).unwrap();
        for alg in [Algoritmo::MejorHueco, Algoritmo::PeorHueco] {
            let r = simular(&procesos, alg);
            assert_eq!(
                r.estadisticas.len() + r.rechazados.len(),
                procesos.len(),
                "{}: no todos los procesos se ejecutaron",
                f.display()
            );
            for inst in &r.instantaneas {
                comprobar_mapa(&inst.particiones)
                    .unwrap_or_else(|e| panic!("{} t={}: {e}", f.display(), inst.instante));
            }
            // Comprobación sobre el texto generado: la suma de tamaños de cada línea es 2000.
            for linea in salida::formatear(&r).lines() {
                let suma: u32 = linea
                    .split('[')
                    .skip(1)
                    .map(|b| b.trim_end_matches([']', ' ']).rsplit(' ').next().unwrap().parse::<u32>().unwrap())
                    .sum();
                assert_eq!(suma, MEMORIA_TOTAL, "{}: {linea}", f.display());
            }
            // La última línea siempre es la memoria vacía.
            let ultima = salida::formatear(&r).lines().last().unwrap().to_string();
            assert!(ultima.ends_with("[0 hueco 2000]"), "{}: {ultima}", f.display());
        }
    }
}
