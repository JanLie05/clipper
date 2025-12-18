mod client;
mod commands;
mod composer;
mod handler;
mod hotword;
mod voice;
use {
  composer::Director,
  std::{
    env,
    sync::{Arc, Mutex},
    time::Duration,
  },
};

#[tokio::main]
async fn main() {
  let clip_duration: Option<Duration> = match env::var("DURATION") {
    Ok(v) => Some(Duration::from_millis(
      v.parse().expect("Was unable to parse duration!"),
    )),
    Err(_) => None,
  };

  let director = Arc::new(Mutex::new(Director::new(48_000, clip_duration)));

  let _client = client::DiscordClient::new(
    &env::var("TOKEN").expect("TOKEN was not provided!"),
    director,
  )
  .await
  .expect("Error starting discord client.");

  println!("Discord bot started with hotword detection enabled!");
  println!("Waiting for hotword: 'Ok Garmin, Video speichern'");

  // Keep the main thread alive
  tokio::signal::ctrl_c().await.expect("Failed to listen for Ctrl+C");
  println!("Shutting down...");
}
