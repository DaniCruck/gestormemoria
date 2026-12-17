//! Estructuras de datos básicas: procesos y particiones.

/// Capacidad total de la memoria simulada.
pub const MEMORIA_TOTAL: u32 = 2000;
/// Unidad mínima de asignación: toda petición se redondea a un múltiplo de este valor.
pub const UNIDAD: u32 = 100;

/// Redondea una petición de memoria al múltiplo de `UNIDAD` inmediatamente superior.
/// Ej.: 250 -> 300, 300 -> 300, 1 -> 100.
pub fn redondear(memoria: u32) -> u32 {
    memoria.div_ceil(UNIDAD) * UNIDAD
}

/// Un proceso tal y como se lee del fichero de entrada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proceso {
    pub nombre: String,
    pub llegada: u32,
    /// Memoria solicitada (sin redondear).
    pub memoria: u32,
    /// Tiempo de ejecución (en ticks).
    pub duracion: u32,
}

impl Proceso {
    /// Memoria que realmente se le asigna (múltiplo de `UNIDAD`).
    pub fn memoria_asignada(&self) -> u32 {
        redondear(self.memoria)
    }
}

/// Estado de una partición: libre (hueco) u ocupada por un proceso.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Estado {
    Libre,
    Ocupada {
        proceso: String,
        /// Ticks que le quedan al proceso para terminar.
        tiempo_restante: u32,
    },
}

/// Una partición contigua de la memoria.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Particion {
    pub inicio: u32,
    pub tamano: u32,
    pub estado: Estado,
}

impl Particion {
    pub fn hueco(inicio: u32, tamano: u32) -> Self {
        Particion { inicio, tamano, estado: Estado::Libre }
    }

    pub fn es_libre(&self) -> bool {
        matches!(self.estado, Estado::Libre)
    }

    /// Nombre del proceso o la palabra literal `hueco`.
    pub fn etiqueta(&self) -> &str {
        match &self.estado {
            Estado::Libre => "hueco",
            Estado::Ocupada { proceso, .. } => proceso,
        }
    }

    pub fn fin(&self) -> u32 {
        self.inicio + self.tamano
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redondeo_a_multiplos_de_100() {
        assert_eq!(redondear(1), 100);
        assert_eq!(redondear(100), 100);
        assert_eq!(redondear(250), 300);
        assert_eq!(redondear(1999), 2000);
    }
}
