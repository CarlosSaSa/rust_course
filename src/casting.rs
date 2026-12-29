// Surprimir los errores de casting los cuales causan overflow
#![allow(overflowing_literals)]
use crate::enums::Color;

/**
 * Coercion: Conversion de tipos explicita entre tipos primitivos
 * Casting: Pueden desempeñarse con la palabra clave as
 */
pub fn casting() {
    println!("{}", "*".repeat(100));

    let decimal = 65.4321_f32;
    // let integer: u8 = decimal; // Sin conversión explicita, marca error

    // Conversion explicita
    let integer = decimal as u8;
    let character = integer as char;

    // let character = decimal as char; // Error, no se puede convertir
    println!("Casting: {} -> {} -> {}", decimal, integer, character);

    println!("1000 as a u16 is: {}", 1000 as u16); // 1000 si cabe en un u16
    // 1000 no cabe en un u8, se trunca su valor, es ncesario usar overflowing_literals
    println!("1000 as u8 is: {}", 1000 as u8);  // imprime 232
    println!("-1 as u8 is: {}", (-1i8) as u8); // -1 + 255 = 254 convertir un entero con signo a uno sin signo

    // Para numeros positivos, es lo mismo que un moduilo
    println!("1000 mod 256 is : {}", 1000 % 256); // 232
    println!(" 128 as a i16 is: {}", 128 as i16); // 126 no se trunca

    println!(" 128 as a i8 is : {}", 128 as i8); // Complemento de 128 es -128

    println!("nan as u8 is : {}", f32::NAN as u8); // 0

    // Numeros literales pueden ser tipados al agregar el tipo como sufijo.
    let x = 1u8; 
    let y = 2u32; 
    let z = 3f32;

    println!("size of `x` in bytes: {}", std::mem::size_of_val(&x));
    println!("size of `y` in bytes: {}", std::mem::size_of_val(&y));
    println!("size of `z` in bytes: {}", std::mem::size_of_val(&z));

    // En cuanto a la inferencia, por ejemplo
    let mut vec = Vec::new(); // El compilador no sabe que tipos va a almacenar, asi que lo marca como Vec<_> es decir de cualquier cosa
    // al insertar un elmento el compilador ya sabe de que tipo es
    vec.push(x); // Es un vector de u8
    println!("Vector: {:?}", vec);
}


/**
 * Types: Usado para dar un nuevo nombre a un tipo existente. Los tipos
 * deben de ser UpperCamelCase o el compilador lanzará un warning, los primitivos 
 * como usize, f32 pueden omitir esa regla.
 * Los types no ofrecen seguridad de tipos extras ya que los alias no son nuevos tipos
 */

type NanoSecond = u64; 
type Inch = u64;
type U64 = u64;

pub fn aliasing() {
    println!("{}", "*".repeat(100));
    let nanoseconds: NanoSecond = 5 as U64;
    let inches: Inch = 2;

    println!("{} nanoseconds + {} inches = {} unit?",
             nanoseconds,
             inches,
             nanoseconds + inches);
}