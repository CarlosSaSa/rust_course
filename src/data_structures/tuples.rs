pub fn tuples_exercises() {

    println!("{}", "*".repeat(100));
    println!("Data structures - Tuples ");

    // 1. Tipos mezclados, de tamaño fijo
    let persona: ( &str, u32, bool ) = ( "Ana", 30, true );

    // Se puede acceder por posición
    println!("{} tiene {} años", persona.0, persona.1 );

    // Se puede destructurar los valores de una tupla
    let ( nombre, edad, activa ) = persona;
    println!("{nombre} {edad} {activa}");

    // Ignorar partes con la variable comodin
    let ( _, edad, _ ) = persona;
    println!("edad: {edad}");

    // Una tupla vacia esta dada por el tipo unit: ()
    let nada: () = ();
    println!("Tupla vacia: {nada:?}");

    // Devolver varios valores
    let ( cociente, resto ) = diviir(17, 5);
    println!("{cociente}, {resto}");

}

// Una utilidad es usar las tuplas para devolver varios valores
fn diviir( a: i32, b: i32 ) -> ( i32, i32 ) {
    ( a / b, a % b )
}

