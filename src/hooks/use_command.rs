#[macro_export]
macro_rules! use_command {
        ($(#[$attr:meta])* pub async fn $name:ident($($params:tt)*) -> $ret:ty $body:block) => {
                $(#[$attr])*
                pub async fn $name($($params)*) -> $ret $body

                inventory::submit! {
                        $crate::structs::command::CommandRegistration::new($name)
                }
        };
}