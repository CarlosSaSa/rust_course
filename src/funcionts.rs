/* Funciones */

use std::{fmt::Display, num::ParseIntError};

pub fn functions_01() {
    println!("{}", "*".repeat(100));

    // Con un parametro de tipo mut solo se afecta a la copia local, el valor real no se modifica
    fn cuenta_regresiva( mut n: i32  ) {
        while n > 0 {
            println!("{n}");
            n+=-1;
        }
        println!("Valor final de mut n: {n}");
    }

    let numero_cuenta_regresiva = 20;
    println!("Valor antes de función con mut: {numero_cuenta_regresiva}"); // 20
    cuenta_regresiva(numero_cuenta_regresiva); // en local llega a 0
    println!("{numero_cuenta_regresiva}"); // 20 ( no se mutó )

    // 2. Se puede destructurar directamente en la firma de la función, en este caso de destructura una tupla
    fn distancia( (x, y): ( f64, f64 ) ) -> f64 {
        ( x * x + y * y ).sqrt()
    }

    let distancia_param = ( 10.25, 12.16 );
    println!("Distancia: {}", distancia( distancia_param )); // Se destructura

    // 3. Los bloques tambien son expresiones
    let y = {
        let a = 3;
        a * 2 // Valor de retorno de la expresión
    };
    println!("Valor del bloque como expresión: {y}"); // 6

    // 4. Clausulas guard con let-else para salir de la función
    fn primer_caracter_mayusculas( s: &str ) -> Option<char> {

        let Some(c) = s.chars().next() else {
            return  None; // el else DEBE salir: return, break, continue o panic
        };
        Some( c.to_ascii_uppercase() )
    };

    println!("{:?}", primer_caracter_mayusculas("rust")); // Some('R')
    println!("{:?}", primer_caracter_mayusculas(""));     // None
}

pub fn functions_02() {

    // 1. Devolver multiples valores, para eso se pueden usar las tuplas o los structs
    fn min_max( v: &[i32] ) -> (i32, i32) {
        let mut min = v[0];
        let mut max = v[0];

        for &x in v {
            if x < min { min = x; }
            if x > max { max = x; }
        }
        (min, max)
    }

    let ( mn, mx ) =  min_max( &vec![10,20,30,40,50] ); // Destructurar una tupla
    println!("min={mn} max={mx}");

    // Con un struct, es mejor cuando los valores tienen un significado propio
    struct Estadisticas {
        suma: i32,
        promedio: f64,
        cantidad: usize
    }

    fn calcular( v: &[i32] ) -> Estadisticas {
        let suma: i32 = v.iter().sum();
        let promedio = v.iter().sum::<i32>() as f64 / v.len() as f64;
        Estadisticas { suma: suma, promedio: promedio, cantidad: v.len() }
    }

    let Estadisticas { suma: sum0, promedio: prom0, cantidad: cant0} = calcular( &[10,20,30,40,50] );
    println!("Suma =>{sum0}, Promedio => {prom0}, cantidad => {cant0}");
}

pub fn functions_ownerhips() {

    // Función que toma un valor y se convierte en su dueña
    fn consumir( s: String ) {
        println!("Consumiendo {s}"); // La función se convierte en su dueña
    } // El valor se libera y s destruye

    // Como se esta pasando el valor, los valores se pueden mutar 
    fn consumir_y_devolver( s: String ) -> String {
        println!("Usando: {s}");
        s.to_uppercase()
    } // Se devielve el valor al caller

    let texto = String::from("Hello world");
    consumir(texto);
    // println!("Greeting: {texto}"); // Error, el valor ha movido
    let otro = String::from("From rust");
    let otro = consumir_y_devolver( otro ); // El valor se devuelve a quien llamo, se devuelve mutado
    println!("Otro: {otro}");

    // Los tipos como i32, f64, bool, char que implementan el trait de copy se copian y no se meuven
    let n = 5;
    fn usar_numeros( x: i32 ) -> i32 { x * 2 };
    usar_numeros(n);
    println!("{n}"); // Como se paso una copia no se alteran los valores, n = 5


}

pub fn functions_references_mutables_inmutables() {

    // Una función que acepta un prestamos de un valor
    fn longitud( s: &String ) -> usize { s.len() }
    
    // Una función que acepta una referencia mutable que altera el valor
    fn push_icon( s: &mut String ) {  s.push('!'); }

    fn multiplicacion( n: i32 ) -> i32 {  n * 2 };  // lso tipos simples pasa una copia

    // Los tipos simples como i32, f64, etc...necesitan la desrefenciación para mutarse
    fn incrementar( n: &mut i32 ) { *n += 1; };

    let mut saludo = String::from("Hello world from rust");
    println!("Longitud del saludo: {}", longitud( &saludo ) );
    push_icon( &mut saludo );
    println!("Saludo mutado (con prestamo mutable): {saludo}");

    // Con tipos simples
    let mut n = 10;
    multiplicacion(n);
    println!("Valor de n despues de multiplicar: {n}");
    incrementar(&mut n);
    println!("Valor de n despues de incrementar (referencia mutable): {n}");

}

/**
 * Funcion con Result<T,E> donde Ok(t: T) devuelve un valor o Err(e: E)
 */
pub fn result_error_function() {
    println!("{}", "*".repeat(100));
    println!("Valores y errores con Result<T,E>");

    fn dividir( a: f64, b: f64) -> Result<f64, String> {
        if b == 0.0  {
            return Err(String::from("Division entre 0!")) ;
        }else {
            return  Ok( a/b );
        }
    }

    // Se puede hacer un amtch para obetener tanto el error como el valor
    match dividir( 5.0, 1.2 ) {
        Ok(i) => println!("Valor de division => {i}"),
        Err( err ) => println!("Ha ocurrido un error => {err}")
    }

    // Pero tambien existe el atajo con el metodo de un unwrap
    let result = dividir( 9.0 , 0.0 ).unwrap_or(10.0); // Devuelve el valor del Ok, si es un Err devuelve el valor por defecto
    // let result2 = dividir(10.0,0.0).unwrap(); // Produce un panic si se devuelve un Err, no usarlo en producción
    // println!("Dividir 9/0: {result2}");
    println!("Dividir 9/0: {result}");

    // 2. Con el operador de ? se puede devolver un valor ya sea de tipo Err o de None para Result y Option
    fn sumar_text( a: &str, b: &str ) -> Result<i32, ParseIntError> {
        let x: i32 = a.parse()?; // Si falla devuelve el Err(ParseIntError)
        let y: i32 = b.parse()?; // Si falla devuelve tambien el Err(ParseIntError) gracias al operador de ?
        Ok( x + y)
    } 

    // Pero el operador de ? tambien funciona sobre el Result<T>
    fn inicial_segundo( nombres: &[&str] ) -> Option<char> {
        let segundo = nombres.get(1)?; // Deuvelve el primer elemento del slice y si no existe gracias al operador de ? devuelve un None automaticamente
        segundo.chars().next()
    }

    println!("{:?}", sumar_text("4", "5") ); // Ok(9)
	println!("{:?}", inicial_segundo(&["Ana", "Beto"])); // Some('B')


}


pub fn traits_bounds_generics() {

    println!("{}", "*".repeat(100));
    println!("Traits bounds with generics");

    // Función que declara un trait sobre un generico
    fn mayor<T: PartialOrd>( a: T, b: T ) -> T {
        if a > b { a } else { b}
    }

    // Función que agrupa varios bounds 
    fn mostrar_doble<T: Display + Clone>( x: T ) {
        // Se puede hacer uso del clone porque el tipo x implementa el trait de Clone
        let copia = x.clone();
        println!("{x} y {copia}");
    }

    // Con la palabra where se puede se pueden hacer firmas mas complejas
    fn resumen<K,V>( clave: K, valor: V ) -> String
        where K: Display,
              V: Display + PartialOrd + Default
    {
        // Como V implementa el trait de Default entonces es posible usar el metodo de default()
        let estado = if valor > V::default() { "positivo" } else { "cero o menor" };
        format!("{clave} = {valor} ({estado})")
    }

    println!("{}", mayor(3, 9)); // i32 implementa PartialOrd
    println!("{}", mayor("pera", "manzana")); // String implementa PartialOrd
    mostrar_doble("hola"); // String implementa isplay + Clone
    println!("{}", resumen("saldo", 150)); // String implementa Display e i32 Display + PartialOrd + Default
}

pub fn impl_traits_params_and_return() {
    println!("{}", "*".repeat(100));
    println!("Traits on params and return");

    // Un parametro que debe implementar un trait, sugar syntax para <T: Displat>
    fn anunciar( x: impl Display ) {
        println!("Anuncio => {x}");
    }

    // Función que devuelve un closure, el closure es una función que acepta un i32 y devuelve un i32
    fn multiplicador( factor: i32 ) -> impl Fn(i32) -> i32 {
        move |x| x * factor
    }

    anunciar(10); // un i32 implmentat display asi como el string
    anunciar("Hello world");

    // Obetner el closure y usarlo
    let multplicador_uno = multiplicador(3);
    let resultado_multiplicador = multplicador_uno( 7 ); // 21
    println!("{resultado_multiplicador}");

}

/**
 * Metodos que apuntan a un struct:
 * 1. &self -> Llama al metodo y solo es de lectura
 * 2. &mut self -> Modifica la estructura
 * 3. self -> Consume la struct
 * 4. sin self -> Se llama con ::<nombre_metodo>
 */
pub fn struct_with_methods() {

    println!("{}", "*".repeat(100));
    println!("Structs with methods through impl");

    struct Cuenta  {
        titular: String,
        saldo: f64
    }

    // Metodos de la estructura
    impl Cuenta {

        // Sin argumento de tipo self solo se puede referenciar con ::
        fn new( titular: &str ) -> Self {
            Self { titular: titular.to_string(), saldo: 0.0 }
        }

        // Metodo de solo lectura
        fn saldo( &self ) -> f64 {
            self.saldo
        }

        // Mtodo que muta un valor, es necesario que la variable sea mut
        fn depositar( &mut self, cantidad: f64 ) {
            self.saldo += cantidad;
        }

        // Mrtodo que muta y que devuelve un error o ok
        fn retirar( &mut self, cantidad: f64 ) -> Result<(), String> {
            if cantidad > self.saldo {
                return  Err( format!("Saldo insuficiente: {}", self.saldo) );
            }
            self.saldo -= cantidad;
            Ok(())
        }

        // Metodo que consume la instancia, apunta directamente a self
        fn cerrar( self ) -> f64 {
            println!("Cerrando cuenta de: {}", self.titular );
            self.saldo
        }
    }

    let mut c = Cuenta::new("Ana"); 
    c.depositar(100.0);

    // Si ocurrio un error entocnes mostramos dicho error
    if let Err(e) = c.retirar(500.0)  {
        println!("Ha ocurrido un error: {e}" );
    }

    // Consultamos el saldo
    let saldo = c.saldo();
    println!("Saldo: {}", saldo );

    // Cerramos la cuenta
    let saldo_final = c.cerrar();
    println!("Saldo final: {}", saldo_final);

    // Lo siguiente no compila ya que ya se consumo la instancia con el c.cerrar()
    // println!("Saldo: {}", c.saldo() );


}