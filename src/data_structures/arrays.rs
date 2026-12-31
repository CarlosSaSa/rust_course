pub fn arrays_examples() {

    println!("{}", "*".repeat(100));
    println!("Arrays");
    // Un array es una secuencia de valores del mismo tipo con tamaño fijo conocido al compilar, viven en el stack
    // Su sintaxis de tipado es: [ tipo; longitud ]
    let dias: [&str; 3] = [ "lun", "mar", "mie" ];
    let ceros: [u8; 5] = [0u8; 5]; // Un array de 100 elementos con puros ceros

    println!("{}", dias[0]);
    println!("{}", dias.len());
    println!("{ceros:?}");

    // Al declarar un array de tipo mut se cambian sus elementos pero no el tamaño
    let mut notas = [ 7, 8, 9 ];
    notas[0] = 10;
    println!("{notas:?}");

    // Con acceso seguro mediante el metodo de `.get()` ya que devuelve un Option
    // si se accede de forma manual como notas[99] produce un panic!
    println!("{:?}", notas.get(1)); // Some(8)
    println!("{:?}", notas.get(99)); // None
     // notas[99]; // ❌ panic en runtime: index out of bounds

    // Para recorrer un array se hace con el ciclo for
    for n in notas  { println!("Nota: {n}") };  
    println!(); // Salto de linea

    // Matriz, un  array de arrays
    let matriz = [ [1,2,3], [4,5,6] ];
    println!("{:?}", matriz);

}