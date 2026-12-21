use std::vec;



pub fn flow_statement() {
    println!("{}", "*".repeat(100));
    println!("Flow statement");

    /*Podemo usar la sentencia if asignada a una variable */
    let n = 10;
    let tipo = if n % 2 == 0 { "par" } else { "impar" }; // Envolver entre parentesis, un if como variable
    println!("Type of {} % 2 == 0 is {}", n, tipo);

    // Ciclo con if-else if -else
    let age = 20;
    if age >= 18 {
        println!("Mayor de edad");
    }else if age >= 13  {
        println!("Eres adolescente")
    }else {
        println!("Menor de edad")
    }

    // Loop con valor de retorno, itera el loop hasta el break y devuelve ese valor
    let r = loop {
        break  42;
    };
    println!("Loop: {}", r );

    // Ciclo while
    let mut i = 0;
    println!("While loop");
    while  i<=10  {
        println!("{}", "*".repeat(i));
        i+=1;
    }

    // Range en rus, de 0 a 4, el ultimo numero es el n-1, es exclusivo
    // si es de tipo 0..=5 entonces es inclusivo
    for i in 0..5  {
        println!("Value in the exlcusive loop: {}", i);
    }

    // Range con el valor inclusivo
    for i in 0..=10  {
        println!("Value of the i in inclusive loop: {}", i);
    }


    // Loop over colletion
    let vect_1 = &vec![1,2,3,4,5];
    let vect_2: Vec<String> = Vec::new(); // Create am empty vect
    println!("Vec is empty: {}", vect_2.is_empty() );

    for i in vect_1  { println!("Value of vec: {}", i*2 ) }
    // Iterate over slice, from a range
    for i in &vect_1[ ..5 ] { println!("Slice from vector: {}", i) }


    println!("{}", "*".repeat(100));
    println!("Match");
    let status_code = 200;

    match status_code {
        200 => println!("Ok"),
        404 => println!("Not found"),
        500 => println!("Server error"),
        _ => println!("Unknow code")    
    }

    // Tamien se puede asignar a una variable
    let status_code = 404;
    let message = match status_code {
        200 => "Success",
        404 => "Not found",
        500 => "Server error",
        _ => "Unknow"
    };
    println!("Message => {}", message);

    // Tambien se pede poner en rangos
    let age = 25;
    match age {
        0..=12 => println!("Niño"), // Rango de 0-12
        13..=17 => println!("Adolescente"), // Rango de 13 a 17
        18..=59 => println!("Adulto"), // Rango de 18 a 59
        _ => println!("Adulto mayor") // Rango de 60 a infiinot
    }





}