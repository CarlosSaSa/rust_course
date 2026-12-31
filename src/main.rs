mod variables;
mod structs;
mod enums;
mod constants;
mod casting;
mod flow_statements;
mod flow_control_02;
mod funcionts;
mod functions_tokio;
mod resources;
use rust_course::saludos::bienvenida;
mod data_structures;

use crate::functions_tokio::{descargar, procesar}; // Uso del crate 

#[tokio::main]
async fn main() -> Result<(), String > {
    
    // 1. Variables
    variables::variables();
    variables::scoping_shadowing();
    variables::shadowing();
    variables::declaration_first();
    variables::freezing();
    variables::basics_data_stuctures();
    variables::basics_slices();
    variables::strings_filter( &String::from("hello world") );
    structs::structs_examples();
    enums::enums_variablss();
    constants::constants_sectios();
    casting::casting();
    casting::aliasing();
    flow_statements::flow_statement();
    flow_control_02::match_function();
    flow_control_02::match_case_with_enum();
    flow_control_02::match_with_structs();
    flow_control_02::match_with_guards();
    flow_control_02::if_let_case();
    flow_control_02::enum_if_let();
    flow_control_02::let_else();
    flow_control_02::while_let();
    funcionts::functions_01();
    funcionts::functions_02();
    funcionts::functions_ownerhips();
    funcionts::functions_references_mutables_inmutables();
    funcionts::result_error_function();
    funcionts::traits_bounds_generics();
    funcionts::impl_traits_params_and_return();
    funcionts::struct_with_methods();
    resources::resources_files::get_date();
    println!("Greeting from crate {}", bienvenida("Rust!"));

    println!("{}", "*".repeat(100));
    println!("Async/Await and Futures");

    let uno = functions_tokio::descargar(1).await;
    println!("{uno}");

    // Se pueden ejecutar varias task de forma concurrente y esperar a que terminen
    // con join!
    let ( a, b,c ) = tokio::join!( descargar(1), descargar(2), descargar(3) );
    println!("{a} {b} {c}");

    // Con el operador de ? si ocurre un error se retorna automaticamente el Err, por ende el main debe retornar un Result
    let largo = procesar(5).await?;
    println!("largo: {largo}");
    
    // Tmabien se pueden usar los closures async 
    let tarea = async move|x: u32| descargar( x * 10).await;
    println!("{}", tarea( 7 ).await ); 
    
    // Importación desde directorios
    data_structures::tuples::tuples_exercises();
    data_structures::arrays::arrays_examples();
    data_structures::slices::slices_example();
    data_structures::structs::structs_examples();
    
    Ok(())
}
