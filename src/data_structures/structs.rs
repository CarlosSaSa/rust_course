// 1. Struct con campos nombrados, es el mas comun
#[derive(Debug)]
struct Producto {
    nombre: String,
    precio: f64,
    stock: u32
}

// 2. Tuple Struct: Campos sin nombres, util para newtypes
#[derive(Debug, Clone, Copy)]
struct Metros( f64 );

// 3. Un Unit Struct: Sin campos( marcadores. se debe de implementar los traits)
struct Marcador;

// Metodos para el struct de Producto
impl Producto {

    fn new( nombre: &str, precio: f64 ) -> Self {
        Self { nombre: nombre.to_string(), precio, stock: 0 }
    }

    fn default() -> Self {
        Self{ nombre: String::default(), precio: f64::default(), stock: 0 }
    }

    fn valor_inventario( &self ) -> f64 {
        self.precio * self.stock as f64
    }
}

pub fn structs_examples() {
    println!("{}", "*".repeat(100));
    println!("Structs...");

    // Un struct mutable 
    let mut p = Producto::new("Teclado", 450.0 );
    p.stock = 10; // Modificación de una variable, requiere de mut
    println!("Valor de struct: {p:?}");
    println!("Valor: {}", p.valor_inventario() );

    // Rust tiene el Field Init Shorthand: Si la variable se llama igual que el campo, se omite en la declaración
    let nombre = String::from("Mouse");
    let precio = 200.0;
    let m = Producto{ nombre, precio, stock: 5 }; // Se omiten la asignación de las variables

    // Struct update: Copiar el resto de campos de un struct desde otro
    let m2 = Producto{ nombre: "Mouse Pro".to_string(), ..m  };
    let m3: Producto = Producto{ nombre: "Mouse Neon".into(), ..Producto::default() }; // Se copian los valores, los valores mas a la izquierda se consevan
    println!("{m2:?}"); // Producto { nombre: "Mouse Pro", precio: 200.0, stock: 5 }
    println!("{m3:?}"); // Producto { nombre: "Mouse Neon", precio: 0.0, stock: 0 }

    // Newtype: evita confundir unidades
    let d = Metros(42.5);
    println!("{} m", d.0 );

}
