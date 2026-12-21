use std::mem;


pub fn variables() {
   
    // 1. Inutable variables
    let x = 10;
    println!("Inmutable variable: {x}");
    
    // 2. Mutable variables
    let mut y = 50;
    println!("Mutable variable: {y}");
    y = 100;
    println!("New mutable value variable: {y}");

    let long_value = 100_000_000;
    println!("Long value => {long_value}");

    let z = 1.5; // Float type
    let t = true; // Boolean type
    let c = 'Z'; // Char type

    println!("Float value => {z}");
    println!("Boolean value => {t}");
    println!("Char value => {c}");

    // El compilador puede advertir sobre variables no usadas, para que sean
    // silenciados se prefija el nombre de la variable con un guion bajo
    let _unused_variable = 3u32;

}

pub fn scoping_shadowing() {
    // Las varaibles tienen un scope y estan restringidas para vivir en un bloque
    let long_lived_binding = 1;

    // Lo siguiente es un bloque y tiene un scope menor que la función main
    {
        let short_lived_binding = 2;
        println!("inner short: {}", short_lived_binding);
    }

    // Error, la variable dentro del bloque ya no existe
    // println!("outer short: {}", short_lived_binding);

    println!("Outer long: {}", long_lived_binding );

}

pub fn shadowing() {
    println!("{}", "*".repeat(100));
    println!("Shadowing");

    let shadowed_binding = 1;

    {
        println!("Before being shadowed: {}", shadowed_binding);
        let shadowed_binding = "abc";
        println!("shadowed in inner block: {}",shadowed_binding )
    }
    println!("Outside inner block: {}", shadowed_binding);

    let shadowed_binding = 2;
    // shadowed_binding = 10; // Error no es mutable
    println!("Shadowed in outer block: {}", shadowed_binding);
}

pub fn freezing() {
    // Cuando los datos son vinculados por el mismo nombre de inmutabilidad, se congela, los datos congelados
    // no pueden ser modifiaados hasta que el binding inmutable salga del scope
    let mut _mutable_integer = 7i32;
    {
        // Shadowing por inmutabilidad
        let _mutable_integer = _mutable_integer; // Asignación de let hacia un let mut
        // _mutable_integer = 50; // Error: _mutable_integer es inmutable en este scope
    }

    // _mutable_integer no esta congelado en este scope 
    _mutable_integer = 3;
    println!("{}", _mutable_integer);
}


pub fn declaration_first() {
    // Es posible declarar una variable e inicializarla despues, pero todas deben estar inicialiazadas antes de usarlas,
    // el compilador prohibe el uso de variables no inicializadas, np es cop,umn declarar una variable e inicializarla despuees, 
    // por eso es mejor declarar e inicializar una variable donde es usada. 

    let a_binding;
    {
        let x = 2; 
        a_binding =  x * x; // Inicialización de la variable
    }
    println!("a binding: {}", a_binding); // 4
    let another_binding ;
    // println!("Antother binding: {}", another_binding); // X Error: No se puede usar una variable no inicializada

    another_binding = 1;
    println!("Another binding: {}", another_binding);

}

pub fn basics_data_stuctures() {

    println!("****************");

    // 1. Tuples
    // 1.1 - Tuple with typing
    let tup: ( i32, f64, u8 ) = ( 500, 6.4, 1 );
    println!("Tuple => {:?}", tup);
    
    // 1.2 - Tuple with dynamic data types
    let dinamyc_tuples = ( 1, 2, 3, 0.1, 'a', true );
    println!("Tuple => {:?}", dinamyc_tuples);

    // 1.3 Accesing its values with index
    println!("Long tuple first value: {}", dinamyc_tuples.0 );
    println!("Long tuple second value: {}", dinamyc_tuples.1 );
    
    // 1.4: Long tuples ( more than 12 values ) cannot be printed
    // let too_long_tuple = (1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13);
    // println!("Too long {:?}", too_long_tuple ); // ¡ ERROR !    

    // 1.5 Destructuring values from typle
    let ( a, b, c ) = tup; // All variables must be destuctured
    println!("a: {}, b: {}, c: {}", a, b, c);

}

pub fn basics_slices() {
    println!("****************");
    println!("Arrays");
    // Fixed-size array with signarure [<data_type>; <size>]
    let xs: [i32; 5] = [ 1,2,3,4,5 ];
    let ys: [i32;500 ] = [2;500]; // Initiziales array with same values: [<value>;<total_repeeat>]
    println!("Array with fixed-length: {:?}", xs);
    println!("Array  initialize with same value: {:?}", ys);
    println!("First element: {}",xs[0]);
    println!("Second element: {}",xs[1]);
    println!("Length of array: {}",ys.len() );
    println!("Size of array in memory (stack) on bytes: {}", mem::size_of_val(&xs) );
    // Arrays can be borrowed with references as slices
    println!("Borrow the whole array as slice");
    analyze_slice(&ys);
    println!("Slice from array: {:?}", &xs[1..4]); // &xs[ <start>..<end> ] where end is n-1

    // Empty slices
    let empty_slice: [u32;0] = [];
    assert_eq!( &empty_slice, &[] );

    // An slice can be safely accessed using the method with .get, which return 
    // an Option,
    for x in 0..xs.len() + 1 { // One element more
        match xs.get(x) {
            Some(value) => println!("Value of array: {}", value),
            None => println!("Opps, value cannot be found!")
        }
    }
}


// Function that receives an slice ( an array can be a slice )
fn analyze_slice( slice: &[i32] ) {
    println!("First element of slice: {}", slice[0]);
    println!("Length of slice: {}", slice.len());
}

pub fn strings_filter( s: &str ) {
    let some_value = Some( s.trim() ).filter( |x| !x.is_empty() );
    println!("Some value: {:?}", some_value );
}