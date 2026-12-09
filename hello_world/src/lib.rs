#[path="main.rs"]
mod main_module;

pub fn hello_world(){
    main_module::export_main();
}