mod plugins;
mod bot;
mod types;

#[tokio::main]
async fn main() -> Result<(), types::Error> {
    bot::start().await
}
