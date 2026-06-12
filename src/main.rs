// 1. Un enum que no solo clasifica, ¡sino que guarda información adentro!
#[derive(Debug)]
enum TipoAlerta {
    Normal,
    StockMinimo(i32), // Guarda cuántas unidades faltan para el ideal
    Critico(i32),
}

#[derive(Debug)]
struct Articulo {
    nombre: String,
    cantidad: i32,
    alerta: TipoAlerta,
}

fn main() {
    // 2. Creamos un Vector MUTABLE en memoria RAM (se puede modificar)
    let mut inventario_ram: Vec<Articulo> = Vec::new();

    // 3. Agregamos elementos al vector usando .push()
    inventario_ram.push(Articulo {
        nombre: String::from("Teclado Mecánico"),
        cantidad: 15,
        alerta: TipoAlerta::Normal,
    });

    inventario_ram.push(Articulo {
        nombre: String::from("Mouse Óptico"),
        cantidad: 3,
        // Alerta personalizada: le faltan 7 unidades para el stock ideal
        alerta: TipoAlerta::StockMinimo(7),
    });

    inventario_ram.push(Articulo {
        nombre: String::from("Monitor 24'"),
        cantidad: 0,
        alerta: TipoAlerta::Critico(4),
    });

    // 4. Recorremos el vector en memoria para analizar los datos
    println!("=== REPORTE DE ALERTAS EN MEMORIA ===");
    for articulo in &inventario_ram {
        match articulo.alerta {
            TipoAlerta::Normal => {
                println!(
                    "✅ {}: Stock óptimo ({} unidades).",
                    articulo.nombre, articulo.cantidad
                );
            }
            TipoAlerta::StockMinimo(faltantes) => {
                println!(
                    "⚠️ {}: ¡Alerta! Quedan solo {}. Faltan {} para el ideal.",
                    articulo.nombre, articulo.cantidad, faltantes
                );
            }
            TipoAlerta::Critico(dias) => {
                println!(
                    "🚨 {}: ¡STOCK EN CERO!desde {} dias , Reponer urgente.",
                    articulo.nombre, dias
                );
            }
        }
    }
}
