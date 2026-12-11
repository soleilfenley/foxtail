mod hooks;
mod plugins;
mod structs;
mod bot;
mod types;

#[tokio::main]
async fn main() -> Result<(), types::Error> {
    bot::start().await
}
