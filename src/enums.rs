#![allow(dead_code)]

/*
    Un enum permite crear un tipo el cual puede ser uno de diferentes variantes
    Cualquier variante la cual es valida como un struct tambien es valido en un enu.
*/
enum WebEvent {
    // Una varianete de enum puede ser como una 'unidad'
    PageLoad,
    PageUnload,
    KeyPress(char), // Como las strcuts de tipo tuple
    Paste(String),
    Click{ x: i64, y: i64 } // Como los structs de C
}


// Un enum puede referenciarse a un alias
#[derive(Debug)]
enum VeryVerboseEnumOfThingsToDoWithNumbers{
    Add,
    Substract
}

// Alias, util cuando el nombre es muy verboso
type Operations = VeryVerboseEnumOfThingsToDoWithNumbers;

// Enums de prueba
enum Stage {
    Beginner,
    Advanced
}

enum Role {
    Student,
    Teacher,
}

// Los enums se pueden declarar como los de C, donde el discriminador
// empieza en 0
enum Number {
    Zero, 
    One, 
    Two
}
// Un enum con discriminador explicito
pub enum Color {
    Red = 0xff00000,
    Green = 0x00ff00,
    Blue = 0x0000ff,
}

// Una función que toma un enum de tipo WebEvent como argumento y no devuelve nada
fn inspect( event: WebEvent ) {

    match event {
        WebEvent::PageLoad => println!("Page loaded"),
        WebEvent::PageUnload => println!("Page unloaded"),
        WebEvent::KeyPress(c) => println!("Pressed: '{}' ", c),
        WebEvent::Paste(s) => println!("Pasted => '{}' ", s),
        WebEvent::Click { x, y } => println!("Clicked at x={}, y = {} ", x,y)
    }
}


pub fn enums_variablss() {
    println!("{}", "*".repeat(100) );
    println!("Enums");

    // Declare some enums variables
    let pressed = WebEvent::KeyPress('A');
    let pasted_text = WebEvent::Paste( "hello world".to_owned() );
    let page_loaded = WebEvent::PageLoad;
    let click = WebEvent::Click { x: 10, y: 20 };
    let page_unload = WebEvent::PageUnload;

    inspect( pressed );
    inspect( pasted_text );
    inspect( page_loaded );
    inspect( click );
    inspect( page_unload );
    // inspect( page_unload ); ERROR: Cambia de owner

    // Uso del enum con el alias
    let x = Operations::Add;
    let y = Operations::Substract;
    println!("{:?} {:?}", x, y );

    // Con use se puede hacer uso de los elementos del enum sin ncesidad de escribir el path completo
    use Stage::{  Beginner, Advanced}; // Sus elementos estarán disponibles como si fueran variables
    use Role::*; // Se importan todos los elementos del enum como clave

    let first_stage = Beginner; // Equivalente a Stage::Beginner
    let first_role = Student; // Equivalente a Rol::Student

    match first_stage {
        Beginner => println!("You are beginner"),
        Advanced => println!("You are advanced")
    }

    match first_role {
        Student => println!("Student are acquiring kwnoledge"),
        Teacher => println!("Teachers are spreading knowledge")
    }

    println!("zero is {}", Number::Zero as i32);
    println!("one is {}", Number::One as i32);

    println!("roses are #{:06x}", Color::Red as u32);
    println!("violets are #{:06x}", Color::Blue as u32);


}