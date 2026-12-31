/**
 * Un slice Es un array dinamico en longitud, y parte de una parte contigua de un array
 * como Vec o String
 */
pub fn slices_example() {
    println!("{}", "*".repeat(100));
    println!("Slices...");

    // 1. Declarar un slice con vec
    let numeros = vec![10,20,30,40,50];
    let todo = &numeros; // Un vista completa, es un prestamo
    let medio = &numeros[1..4]; // Un parte, de [20,30,40]
    let inicio = &numeros[..2]; // desde el inicio hasta el elemento 1 -> [10,20]
    let fin = &numeros[3..]; // Dede un inicio hasta el final -> [40,50];

    println!("{todo:?}, {medio:?}, {inicio:?}, {fin:?}");

    // 2. Un slice mutable
    let mut datos = vec![1,2,3,4];
    let mut datos_array = [1,2,3,4];

    // Para mutarla podria ser modificar directamente el array
    datos[1] = 100; // Es inseguro ya que podria provocar un panic!
    println!("Data: {datos:?}");

    //  o mutar una parte del slice, ya se todo o una parte, igual mutará la original
    let parte = &mut datos_array[2..];
    parte[1] = 100; // Muta el segundo elemento del slice que seria el tercer elemento del original
    println!("Data from array: {datos_array:?}");

    // Una forma segura es usar el siguiente metodo
    if let Some(indx) = datos.get_mut(2) { // Si el slice tiene un elemento en su posicion 2 entocnes lo muta
        *indx = 100_000;
    }
    println!("Slice mutated: {datos:?}");

    // Uso de la función
    println!("{}", suma(&numeros));
    println!("{}", suma(&[1,2,3])); // Una misma referencia
    println!("{}", suma( medio )); // Desde el slice, se pasa la referencia

}

/*
    Una función que recibe un slice y suma sus elmentos
*/
fn suma( v: &[i32] ) -> i32 { v.iter().sum() }
