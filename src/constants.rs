
/**
 * Se tienen dos constants los cuales pueden ser declarados en cualquier scope 
 * incluido el global, ambos requieren anotación explicita
 * const: Un valor que no cambia, el caso mas comun
 * static: Una variable mutable posiblemente con el lifetime de 'static. 
 * Acceder o modificar una variable estatica mutable se considera unsafe
 */

// Las variables globales deben ser declaradas fuera de todos los scopes, todas requieren su tipo
static LANGUAGE: &str = "Rust";
// static FRAMEWORK = "Axum"; Error- require de la anotación explicita
const THRESHOLD: i32 = 10;

fn is_big( n: i32 )  -> bool {
    // Se pueden acceder a las constantes
    n > THRESHOLD
}


pub fn constants_sectios() {
    println!("{}", "*".repeat(100) );


    let n = 16;

    // Acceder desde una función
    println!("This is: {}", LANGUAGE);
    println!("This threshold is: {}", THRESHOLD);
    println!("{} is {}", n, if is_big( n ) { "big" } else { "small" }  )

    // THRESHOLD = 5;  // No se pueden modificar las constantes

}