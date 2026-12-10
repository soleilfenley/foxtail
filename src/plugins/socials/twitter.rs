use crate::types::Error;
use poise::serenity_prelude as serenity;

pub async fn send_latest(http: &serenity::Http) -> Result<(), Error> {
        let handle = std::env::var("X_USERNAME")?;
        let url = format!("https://fxtwitter.com/{handle}/feed.xml");
        let client = reqwest::Client::builder()
                .user_agent("curl/8.22.0")
                .http1_only()
                .build()?;

        let response = client
            .get(&url)
            .header(reqwest::header::ACCEPT, "*/*")
            .send()
            .await?;
        let body = response.bytes().await?;
        let feed = feed_rs::parser::parse(body.as_ref())?;

        let Some(entry) = feed.entries.first() else {
                println!("Feed fetched successfully, but it contains no entries.");
                return Ok(());
        };

        let description = entry
            .title
            .as_ref()
            .map(|title| title.content.as_str())
            .unwrap_or("(no title");

        let url = entry
            .links
            .first()
            .map(|link| link.href.as_str())
            .unwrap_or("(no link)");

        let account_name = feed
            .title
            .as_ref()
            .map(|title| title.content.as_str())
            .unwrap_or(&handle);

        let account_icon = feed
            .logo
            .as_ref()
            .map(|image| image.uri.as_str())
            .or_else(|| feed.icon.as_ref().map(|image| image.uri.as_str()));

        let mut author = serenity::CreateEmbedAuthor::new(account_name);

        if let Some(icon_url) = account_icon {
                author = author.icon_url(icon_url)
        }

        let embed = serenity::CreateEmbed::new()
            .author(author)
            .description(description)
            .url(url);

        let channel_id = std::env::var("X_CHANNEL_ID")?.parse::<u64>()?;
        
        serenity::ChannelId::new(channel_id)
            .send_message(http, serenity::CreateMessage::new().embed(embed))
            .await?;
   
        Ok(())
}