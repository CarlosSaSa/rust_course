#![allow(dead_code)] // Un atributo para ocultar los warnings de codigo no usado. 

// Un struct con el derive de Debug
#[derive(Debug)]
struct Person {
    name: String,
    age: u8
}

// Una unidad de struct sin campos
struct Unit;

// Un tuple struct, es una tupla nombrada
struct Pair( i32, i32 );

// Un struct con dos fields
#[derive(Debug)]
struct  Point {
    x: f32,
    y: f32
}

// Un struct con fields asociados a otro struct
#[derive(Debug)]
struct Rectangle {
    top_left: Point,
    bottom_right: Point
}

pub fn structs_examples() {
    println!("{}", "*".repeat(100));
    println!("Hello world from rust structs");

    // 1. Crear un struct desde variables ya creadas
    let name = String::from("Peter");
    let age = 20;
    let person_peter = Person{ name, age };
    println!("Struct => {:?}", person_peter );

    // 2. Instanciar un struct
    let point = Point{ x: 5.2, y: 0.4 };
    let another_point = Point{ x: 10.3, y: 0.2 };
    println!("Point coordinates: ({},{})", point.x, point.y);

    // Instanciar un struct que hace referencia a un struct
    let rectangle_a = Rectangle{ top_left: point, bottom_right: another_point }; // El valor de another point cambia de owner a bottom_right
    let another_rectangle = Rectangle{ 
        top_left: Point { x: 10.10, y: 20.20 } ,
        bottom_right: Point { x: 20.12, y: 50.10 }
    };
    // println!("Another point: {:?}", another_point ) // Error, el valor de another_point fue movido hacia el struct
    println!("Rectangle: {:?}", rectangle_a );
    println!("Another Rectangle: {:?}", another_rectangle );
    println!("Top coordinates: x: {} y: {} ", another_rectangle.top_left.x, another_rectangle.top_left.y );

    // Crear un nuevo struct apartir de otro, se actualizan las claves
    let old_point = Point{ x: 100.20, y: 200.120 };

    // Se actualizan las claves del struct, el valor del struct NO es movido y si existen ambas claves del struct original se conservan
    let new_point_updated = Point{ x: 10.5, y: 0.0, ..old_point  };  

    // Solo se actualizan las claves que no estan presentes en el struct
    let new_point_updated_2 = Point{ x: 50.2, ..old_point };

    println!( "Old point: {:?}", old_point );
    println!("New point, all keys are conserved: {:?}", new_point_updated );
    println!("New point, overwriting the y key cause don't exists: {:?}", new_point_updated_2 );

    // Se pueden destructurar los campos del struct
    let Point { x: another_point_x, y: another_point_y } = old_point;
    println!("Values destructured from Point struct: x={}, y={}", another_point_x, another_point_y);



}