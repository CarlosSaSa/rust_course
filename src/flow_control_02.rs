#[allow(dead_code)]  // require to silence warnings 
use std::vec;

enum Color {
    Red,
    Blue, 
    Green, 
    RGB(u32, u32, u32),
    HSV(u32, u32, u32),
    HSL(u32, u32, u32),
    CMY(u32, u32, u32),
    CMYK( u32, u32, u32, u32 )
}


pub fn flow_control() {
    println!("{}", "*".repeat(100));
    println!("Flow of control");

    // if-else statement
    let n = 5;
    if n < 0 {
        println!("{} is negative", n)
    }else if n > 0 {
        println!("{} is positive", n);
    }else {
        println!("Is zero");
    }
    
    // If statement can be assigned to a variable
    let big_n = if n < 10 && n > -10 { 10 * n } else {
        println!(", and is a big number, halve the number");
        n/2 // without semiclon equivalent to return, return an i32
    };
    println!("{} -> {}", n, big_n);

    /*
      2. Infinite loop: With loop keywoard, brak to exit from loop, 
      continue to skip the rest of the iteration and start a new onbe
    */
    let mut count = 0u32;
    println!("Let's count until infinity");
    loop {
        count += 1;
        if count == 3 {
            println!("three");
            continue; // Saltarse el resto de la iteración
        }
        println!("{}", count);
        if count == 5 { 
            println!("OK, that's enough");
            break; // Salir del loop
        }
    }
    println!("End loop");

    // Un loop puede mutar un valor y ser asigando a otra varianle
    let mut counter = 0;
    let result = loop {
        counter+=1;
        if counter == 10 {
            break counter * 2; // 20, despues del break es lo que se retorna
        }
    };
    println!("Value of counter is: {}", result);

    println!("While loop");
    let mut n = 1;
    while n < 101 {
        if n % 15 == 0 {
            println!("fizzbuzz");
        }else if n % 3 == 0 {
            println!("fizz");
        }else  if n % 5 == 0 {
            println!("buzz");
        }else {
            println!("{}", n);
        }
        n+=1; // Increment counter
    }
    println!("End while loop");
}

pub fn for_and_range() {

    println!("{}", "*".repeat(100));
    println!("For and range...");

    // El siguiente loop itera desde 1 hasta 100, ya que no es inclusivo
    for n in 1..101  {
        if n % 5 == 0 {
            println!("fizzbuzz");
        }else if n % 3 == 0 {
            println!("fizz")
        }else if n % 5 == 0 {
            println!("buzz");
        }else {
            println!("{}", n);
        }
    }

    // Para incluir el ultimo numero del rango hay que incluirlo con =n, por ejemplo, de 1 a100
    for i in 1..=100  {
         if i % 5 == 0 {
            println!("fizzbuzz");
        }else if i % 3 == 0 {
            println!("fizz")
        }else if i % 5 == 0 {
            println!("buzz");
        }else {
            println!("{}", i);
        }
    }

    // Para contar en sentido inverso hay que usar .rev
    for i in ( 1..100 ).rev()  {
        println!("Inverse count: {}", i);
    }

    // Por defecto un ciclo for aplicará la función de into_iter hacia la colección
    // los metodos de into_iter, iter e iter_mut manejan la conversión de una colección hacia un iterator
    // en diferentes maneras al proveer diferentes vistas sobre los datos dentro.
    println!("{}", "*".repeat(100));
    println!("For in collections");
    let names = vec!["Bob", "Frank", "Ferris"];
    for name in names.iter() { // Borrowing de cada elemento
        match name {
            &"Ferris" => println!("There is a rustacean among us!"), // para comparación por igualdad
            _ => println!("Hello {}", name)
        }
    }
    println!("{:?}", names); // NO se ve afectado, los valores se prestados

    println!("With into_iter");
    let names = vec!["Bob", "Frank", "Ferris"];
    for name in names.into_iter()  { // Con into_iter() la colección se consume y no esta disponible para usarse despues
        match name {
            "Ferris" => println!("There is a rustcean among us!"),
            _ => println!("Hello: {}", name)
        }
    }
    // println!("{:?}", names ); // Error

    // 3. Con iter_mut, se puede modificar el elemento de la colección al desreferenciar dicho elemento
    let mut names = vec!["Bob", "Frank", "Ferris"]; // Una colección mutable, necesario
    for name in names.iter_mut()  {  // Se permite nodificar cada elemento con iter_mut
        *name = match name {
            &mut "Ferris" => "There is a rustacean among us!",
            _ => &name
        }
    }
    println!("Names: {:?}", names);
}

pub fn match_function() {
    println!("{}", "*".repeat(100));
    let number = 13;
    println!("Tell me about {}", number);
    match number {
        1 => println!("Equals to one"),
        2 | 3 | 5 | 7 | 9 | 11  => println!("This is a prime"),
        13..=19 => println!("A teen"),
        _ => println!("Ain't special")
    }

    let boolean = true;
    let binary = match boolean {
        false => 0,
        true => 1
    };
    println!("{} -> {}", boolean, binary);

    // 2. Destructuring with a tuple
    let triple = ( 0, -2, 3 );
    println!("Tell me about {:?}", triple);
    match triple {
        (0, y, z) => println!("First is `0`, `y` is {:?}, and `z` is {:?}", y, z), //Destructuring two values when first is zero
        (1, ..) => println!("First is 1 an d the rest doesn't matter"), // Si el primero valor es 1 y los demas no importan
        (.., 2) => println!("Last value is 2 and the rest doesn't matter"),
        ( 3, .., 4 ) => println!("First value is 3 and last value is 4, the rest doesn't matter"),
        _ => println!("It doesn't matter what they are")
    }

    // 3. Destructuting slices
    println!("Destructuting array, we can store slices with <var> @.. operator ");
    let array = [ 1, -2, 6 ];
    match array {
        [0, second, third] => println!( "array[0] = 0, array[1] = {}, array[2] = {}", second, third ),
        [1, _, third ] =>  println!( "array[0] = 1, array[2] = {} and array[1] was ignored", third ), // starts with 1 and extract last item, second element doesn't matters
        [-1, second, .. ] => println!( "array[0] = -1, array[1] = {} and all the other ones were ignored",second),
        [ 3, second, tail @.. ] => println!("array[0] = 3, array[1] = {} and the other elements were {:?}", second, tail ), // Stores the rest elements on tail with operator @.. 
        [ first, middle @.., last ] => println!("array[0] = {}, middle = {:?}, array[2] = {}",first, middle, last) // Combine the patterns to extract the first element, last element and rest in other array
    }    

}

pub fn match_case_with_enum() {

    println!("{}", "*".repeat(100 ));
    let color = Color::RGB( 122, 117, 40);
    println!("What color is it?");
    match color {
        Color::Blue => println!("The color is blue"),
        Color::Red   => println!("The color is Red!"),
        Color::Green => println!("The color is Green!"),
        Color::RGB(r, g, b) => println!("Red: {}, green: {}, and blue: {}!", r, g, b),
        Color::HSV(h, s, v) => println!("Hue: {}, saturation: {}, value: {}!", h, s, v),
        Color::HSL(h, s, l) => println!("Hue: {}, saturation: {}, lightness: {}!", h, s, l),
        Color::CMY(c, m, y) => println!("Cyan: {}, magenta: {}, yellow: {}!", c, m, y),
        Color::CMYK(c, m, y, k) => println!("Cyan: {}, magenta: {}, yellow: {}, key (black): {}!", c, m, y, k),
    }
}

pub fn match_with_structs() {

    println!("{}", "*".repeat(100));
    println!("Destructuring with structs");

    struct Foo {
        x: (u32, u32), // Tuple of ints
        y: u32
    }

    let foo = Foo{ x: ( 1, 2 ), y: 5 };

    // 1. Siempre hacer referencia a los campos de los structs o ignorarlos con el operador de ..
    match foo {
        Foo { x: ( 1, b), y } => println!("First of x is 1, b = {}, y = {}", b, y), 
        Foo { y: 2, x: i  } => println!("y is 2, i = {:?}", i),// Se puede destructurar un valor y poner la upla en otro, el orden no importa
        Foo { y, .. } => println!("y = {}, we don't care about x", y), // Destructurar y e ignroar el resto
        // Foo { y } => println!("y = {}", y) // Error, no se hace mencion a x
    }   

    // Solo se necesit hacer referencia a la definición del struct del lado izquierdo para extraer los valores
    let faa = Foo{ x: ( 1, 2 ), y: 3 };
    // No se necesita un bloque match para destructurar structs
    let Foo { x: x0, y: y0 } = faa; // x0 y y0 toman los nuevos valores
    println!("Outside: x0 = {x0:?}, y0 = {y0} ");

    // El destructuring funciona con los campos anidados
    struct Bar {
        foo: Foo
    }

    let bar = Bar{ foo: Foo { x: (1,2 ), y: 5 } };
    let Bar { foo: Foo { x: x1, y: y1 } } = bar;
    println!("Nested: x1 = {x1:?}, y1 = {y1}");


}

/**
 * Guards: Se usan para verificar condiciones 
 */
pub fn match_with_guards() {

    enum Temperature {
        Celcius(i32),
        Farenheit(i32)
    }

    let temperature = Temperature::Celcius(35);
    match temperature {
        Temperature::Celcius(x) if x > 30 => println!("{x} is above 30 Celsius"), // Si se cumple la condición se deja pasa
        Temperature::Celcius(x) => println!("{} is equal to or below 30 celsisus", x),
        Temperature::Farenheit(t) if t > 86 => println!("{}F is above 86 Fahrenheit", t),
        Temperature::Farenheit(t) => println!("{}F is equal to or below 86 Fahrenheit", t)
    }


    // Para destructurar y obtener la variable de un valor simple se puede usar el operador de @
    fn age() -> u32 { 15 };
    
    println!("Tell me what type of person you are");
    match age()  {
        0 => println!("I haven't celebrated my first birthday yet"),
        n @ 1..=12 => println!("I'm a child of age {:?}", n), // Si el valor actual esta en el rango de 1 a 12 y se extrae el valor
        n@ 13.. 19 => println!("I'm a teen of age {:?}", n),  // mayor a 13 pero menor a 19
        n @ ( 1 | 7 | 15 | 13 ) => println!("I'm a teen of age {:?}", n), // Si toma ciertos valores
        _ => println!("I'm an old person of age")
    }
}

pub fn if_let_case() {
    println!("{}", "*".repeat(100));
    println!("If-let");
    // En algunos casos cuando se usa el matching con enums se puede volver raro, por ejemplo:
    let optional = Some(10);
    match optional {
        Some(i) => println!("This is a really long string and `{:?}`", i),
        _ => {} // Requerido ya que match es exhaustivo
    }

    // Pero la sentencia de if-let es mas limpia para estos casos
    let number = Some(7);
    let letter: Option<i32> = None;
    let emoticon: Option<i32> = None;

    // Con if-let si se destructura hacia Some(i) entonces evalua el bloque:
    if let Some(i) = number { // Some(i) = Some(7)
        println!("Matched: {}", i);
    }
    if let Some(i) = letter {
        println!("Matched {:?}!", i);
    }else {
        // No se puede destructurar, el valor es un None
        println!("Didn't match a number. Let's go with a letter!");
    }

}

/**
 * En algunos casos el if-let tambien puede ser usado para coincidir con cualquier valor de un enum 
**/
pub fn enum_if_let() {

    // 1. Un enum
    enum Foo {
        Bar,
        Baz,
        Qux(i32)
    }

    // 3. Crear algunas variables
    let a = Foo::Bar;
    let b = Foo::Baz;
    let c = Foo::Qux(100);


    // Variable que coincide con Foo::Bar
    if let Foo::Bar = a {
        println!("a is foobar");
    }

    // La variable b no coincide con Foo::Bar
    if let Foo::Bar = b {
        println!("b is foobar");
    }

    // La variable c coincide con Foo:Qux el cual tiene un valor, similar a Some()
    if let Foo::Qux(x) = c {
        println!("c is: {x}");
    }

    // El binding tambien funciona con if-let
    if let Foo::Qux( value @ 100 ) = c {
         println!("c is one hundred");
    }
}

/**
 * Con let-else un patron puede coincider y hacer binding de variables en el alcance circundante como un let
 * normal, o incluso diverghir con break, return o panic cuando el patron no coincide, mejor conocido como el
 * retorno temprano.
 * Se extrae el valor en el ambito actual y si falla se ejecuta el bloque else lo cual esta obligado a divergir, es decir, 
 * salir del flujo normal como: return, break, continue o panic!, la regla es que el bloque else siempre debe diverger ya que si el 
 * el patron no coincidio las variables declaradas a la izquierda no existen en las siguientes lineas
 */
pub fn let_else() {

    fn obtener_dominio( correo: Option<&str> ) -> Option<String> {

        // Si es None se sale temprano de la función
        let Some(texto) = correo else {
            return  None; 
        };

        // Aqui se puede usar de forma segura el texto que se destructuró
        let partes: Vec<&str> = texto.split('@').collect();

        // Si no tiene exactamente 2 partes (usuario y dominio), rechazamos
        let [_, dominio ] = partes.as_slice() else {
            return None;
        };

        Some(dominio.to_lowercase())
    }

    println!("{:?}", obtener_dominio( Some("ana@empresa.com")) );
    println!("{:?}", obtener_dominio(Some("correo_invalido")));
    println!("{:?}", obtener_dominio(None));

}

/**
 * Un bucle while normalmente evalua una expresión booleana, mientras que un bucle while-let evalua un patron en cada
 * iteración, mientras la expresión produzca un valor que coincida con el patron ejecuta el bucle y extra los datos internos,
 * cuando termina de coincidir ( al llegar a nne o a otra varianete enum ) el bucle termina limpiamente
 */
pub fn while_let() {

    println!("{}", "*".repeat(100 ));
    println!("While-let");

    // 1. Consumir una pila mediante un vec, el metodo de pop en un vect devuelve un Option<T> mientras haya datos y none cuando sea vacia
    let mut tareas = vec![
        "Escribir pruebas unitarias",
        "Revisar pull request",
        "Actualizar documentación",
    ];

    // Extración desde el final (LIFO) hasta que pop retore None, es decir, mientras se cumpla el pattern
    while let Some(i) = tareas.pop() {
        println!("Completado: {}", i);
    }  
    println!("Treas penddientes restantes: {}", tareas.len() );

    // Ahora con eunm
    enum Comando {
        Valor(i32),
        Pausar
    }

    let mut flujo = vec![
        Comando::Valor(10),
        Comando::Valor(25),
        Comando::Valor(50),
        Comando::Pausar,
        Comando::Valor(99)
    ].into_iter();

    // Mientras el siguiente elemento del iterador sea un Comando::Valor(n) sesigue iterandi
    while let Some( Comando::Valor(numero) ) = flujo.next()  {
        let doble = numero * 2;
        println!("Valor {} -> Doble {}", numero, doble );
    }

    println!("Flujo detenido por señal distinta a Comando::Valor.");

    // 3. Por ejemplo para combinar un while-let con un let-else
    let mut lecturas = vec![ Some("15"), None, Some("abc"), None, Some("42") ].into_iter();

    while let Some(item) = lecturas.next() { // Mientras haya un elemento 

        // Extraer el valor si existe 
        let Some(texto) = item else  {
            println!("Lectura ausente: (None) saltando...");
            continue;
        };

        let Ok( grados ) = texto.parse::<i32>() else {
            println!("Lectura: '{}' no es un numero valido, saltando...", texto);
            continue;
        };

        println!("Temperatura valida registrada: {}°C ", grados);
    }
}