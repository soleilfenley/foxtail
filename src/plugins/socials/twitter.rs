use crate::types::Error;

pub async fn fetch_latest() -> Result<(), Error> {
        let handle = std::env::var("X_USERNAME")?;
        let url = format!("https://fixupx.com/{handle}/feed.xml");

        let response = reqwest::get(&url).await?.error_for_status()?;
        let body = response.bytes().await?;
        let feed = feed_rs::parser::parse(body.as_ref())?;

        let Some(entry) = feed.entries.first() else {
                println!("Feed fetched successfully, but it contains no entries.");
                return Ok(());
        };

        let title = entry
            .title
            .as_ref()
            .map(|title| title.content.as_str())
            .unwrap_or("(no title");

        let link = entry
            .links
            .first()
            .map(|link| link.href.as_str())
            .unwrap_or("(no link)");

        println!("Newest post: {title}");
        println!("Link: {link}");
        
        Ok(())
}