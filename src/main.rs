mod variables;
mod structs;
mod enums;
mod constants;
mod casting;
mod flow_statements;
mod flow_control_02;
mod funcionts;

fn main() {
    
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

}
