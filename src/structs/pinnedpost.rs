use serde_json::{Value, json};

#[derive(Clone)]
pub struct PinnedPostBuilder {
        components: Vec<Value>,
        pub target_channel: u64
}

impl PinnedPostBuilder {
        pub fn new(target_channel: u64) -> Self {
                Self {
                        components: Vec::new(),
                        target_channel
                }
        }

        pub fn add_text(&mut self, content: &str) -> &mut Self {
                self.components.push(json!({
                        "type": 10,
                        "content": content,
                }));
                self
        }
        pub fn add_separator(&mut self) -> &mut Self {
                self.components.push(json!({
                        "type": 14,
                }));
                self
        }
        pub fn add_gallery(&mut self, urls: Vec<&str>) -> &mut Self {
                let items: Vec<Value> = urls
                    .into_iter()
                    .map(|url| json!({ "media": { "url": url } }))
                    .collect();
                self.components.push(json!({
                        "type": 12,
                        "items": items,
                }));
                self
        }
        pub fn add_section(&mut self, content: &str, accessory: Option<Value>) -> &mut Self {
                let mut section = json!({
                        "type": 9,
                        "components": [
                                { "type": 10, "content": content }
                        ],
                });
                if let Some(acc) = accessory {
                        section["accessory"] = acc;
                }
                self.components.push(section);
                self
        }
        pub fn add_container(&mut self, accent_color: u32, children: Vec<Value>) -> &mut Self {
                self.components.push(json!({
                        "type": 17,
                        "accent_color": accent_color,
                        "components": children,
                }));
                self
        }
        pub fn add_button(&mut self, label: &str, url: &str) -> &mut Self {
                self.components.push(json!({
                        "type": 1,
                        "components": [
                                {
                                        "type": 2,
                                        "style": 5,
                                        "label": label,
                                        "url": url,
                                }
                        ],
                }));
                self
        }

        pub fn build(&self) -> Vec<Value> {
                self.components.clone()
        }

        pub fn is_empty(&self) -> bool {
                self.components.is_empty()
        }
}