/* Funciones */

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