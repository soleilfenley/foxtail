use crate::structs::pinnedpost::PinnedPostBuilder;
use crate::types::{Context, Data, Error};
use crate::use_command;
use crate::hooks::use_discord::serenity;

const ID_ADD_TEXT: &str = "pin:add:text";
const ID_ADD_SEPARATOR: &str = "pin:add:separator";
const ID_ADD_GALLERY: &str = "pin:add:gallery";
const ID_ADD_SECTION: &str = "pin:add:section";
const ID_ADD_CONTAINER: &str = "pin:add:container";
const ID_ADD_BUTTON: &str = "pin:add:button";

const ID_SEND: &str = "pin:send";
const ID_CANCEL: &str = "pin:cancel";
const ID_CONFIRM: &str = "pin:confirm";

const MODAL_TEXT: &str = "pin:modal:text";
const MODAL_GALLERY: &str = "pin:modal:gallery";
const MODAL_SECTION: &str = "pin:modal:section";
const MODAL_CONTAINER: &str = "pin:modal:container";
const MODAL_BUTTON: &str = "pin:modal:button";

const FIELD_CONTENT: &str = "content";
const FIELD_URLS: &str = "urls";
const FIELD_ACCENT: &str = "accent";
const FIELD_LABEL: &str = "label";
const FIELD_URL: &str = "url";

use_command! {
        #[poise::command(slash_command)]
        pub async fn pin(
                context: Context<'_>,
                #[description = "Pin a post to the bottom of a respective channel"] channel: serenity::ChannelId,
        ) -> Result<(), Error> {
                {
                    let mut builders = context.data().pinned_builders.lock().unwrap();
                    builders.insert(
                            context.channel_id().get(), 
                            PinnedPostBuilder::new(channel.get())
                    );
                }

                let reply = poise::CreateReply::default()
                        .content("Build your pinned post:")
                        .components(vec![
                                serenity::CreateActionRow::Buttons(vec![
                                        serenity::CreateButton::new(ID_ADD_TEXT).label("Text"),
                                        serenity::CreateButton::new(ID_ADD_SEPARATOR).label("Separator"),
                                        serenity::CreateButton::new(ID_ADD_GALLERY).label("Gallery"),
                                        serenity::CreateButton::new(ID_ADD_SECTION).label("Section"),
                                ]),
                                serenity::CreateActionRow::Buttons(vec![
                                        serenity::CreateButton::new(ID_ADD_CONTAINER).label("Container"),
                                        serenity::CreateButton::new(ID_ADD_BUTTON).label("Link Button"),
                                        serenity::CreateButton::new(ID_SEND).style(serenity::ButtonStyle::Success).label("Send"),
                                        serenity::CreateButton::new(ID_CANCEL).style(serenity::ButtonStyle::Danger).label("Cancel"),
                                ]),
                        ]);
                context.send(reply).await?;
                Ok(())
        }
}

pub async fn handle_interaction(
        data: &Data,
        context: &serenity::Context,
        interaction: &serenity::Interaction
) {
        match interaction {
                serenity::Interaction::Component(component) => {
                        handle_component(data, context, component).await;
                }
                serenity::Interaction::Modal(modal) => {
                        handle_modal(data, context, modal).await;
                }
                _ => {}
        }
}

pub async fn handle_component(
        data: &Data,
        context: &serenity::Context,
        component: &serenity::ComponentInteraction,
) {
        let channel_id = component.channel_id.get();
        let custom_id = component.data.custom_id.as_str();

        match custom_id {
                ID_ADD_TEXT => {
                        let _ = component
                                .create_response(
                                        context, 
                                        serenity::CreateInteractionResponse::Modal(
                                                serenity::CreateModal::new(MODAL_TEXT, "Add Text").components(vec![
                                                        serenity::CreateActionRow::InputText(
                                                                serenity::CreateInputText::new(
                                                                        serenity::InputTextStyle::Paragraph, 
                                                                        "Content", 
                                                                        FIELD_CONTENT,
                                                                )
                                                                .placeholder("Lorem ipsum..."),
                                                        )
                                                ])
                                        )
                                )
                                .await;
                }
                ID_ADD_SEPARATOR => {
                        if let Some(builder) = data.pinned_builders.lock().unwrap().get_mut(&channel_id) {
                                builder.add_separator();
                        }
                        let _ = component
                            .create_response(context, serenity::CreateInteractionResponse::Acknowledge)
                            .await;
                }
                ID_ADD_GALLERY => {
                        let _ = component
                            .create_response(
                                    context, 
                                    serenity::CreateInteractionResponse::Modal(
                                            serenity::CreateModal::new(MODAL_GALLERY, "Add Gallery").components(vec![
                                                    serenity::CreateActionRow::InputText(
                                                            serenity::CreateInputText::new(
                                                                    serenity::InputTextStyle::Paragraph, 
                                                                    "Image URLs (comma-separated)", 
                                                                    FIELD_URLS
                                                            )
                                                    )
                                            ])
                                    )
                            )
                            .await;
                }
                ID_ADD_SECTION => {
                        let _ = component
                                .create_response(
                                        context, 
                                        serenity::CreateInteractionResponse::Modal(
                                                serenity::CreateModal::new(MODAL_SECTION, "Add Sectiom").components(vec![
                                                        serenity::CreateActionRow::InputText(
                                                                serenity::CreateInputText::new(
                                                                        serenity::InputTextStyle::Paragraph, 
                                                                        "Section Content", 
                                                                        FIELD_CONTENT
                                                                )
                                                        )
                                                ])
                                        )
                                )
                                .await;
                }
                ID_ADD_CONTAINER => {
                        let _ = component
                                .create_response(
                                        context, 
                                        serenity::CreateInteractionResponse::Modal(
                                                serenity::CreateModal::new(MODAL_SECTION, "Add Section").components(vec![
                                                        serenity::CreateActionRow::InputText(
                                                                serenity::CreateInputText::new(
                                                                        serenity::InputTextStyle::Short, 
                                                                        "Accent color (Hexadecimal)", 
                                                                        FIELD_ACCENT
                                                                )
                                                        )
                                                ])
                                        )
                                )
                                .await;
                }
                ID_ADD_BUTTON => {
                        let _ = component
                                .create_response(
                                        context, 
                                        serenity::CreateInteractionResponse::Modal(
                                                serenity::CreateModal::new(MODAL_BUTTON, "Add Link Button").components(vec![
                                                        serenity::CreateActionRow::InputText(
                                                                serenity::CreateInputText::new(
                                                                        serenity::InputTextStyle::Short, 
                                                                        "Label", 
                                                                        FIELD_LABEL
                                                                )
                                                        ),
                                                        serenity::CreateActionRow::InputText(
                                                                serenity::CreateInputText::new(
                                                                        serenity::InputTextStyle::Short, 
                                                                        "URL", 
                                                                        FIELD_URL
                                                                )
                                                        )
                                                ])
                                        )
                                )
                                .await;
                }
                ID_SEND => {
                        let _ = component
                                .create_response(
                                        context, 
                                        serenity::CreateInteractionResponse::Message(
                                                serenity::CreateInteractionResponseMessage::new()
                                                        .content("Send this pinned post?")
                                                        .components(vec![serenity::CreateActionRow::Buttons(vec![
                                                                serenity::CreateButton::new(ID_CONFIRM)
                                                                        .style(serenity::ButtonStyle::Success)
                                                                        .label("Confirm"),
                                                                serenity::CreateButton::new(ID_CANCEL)
                                                                        .style(serenity::ButtonStyle::Danger)
                                                                        .label("Cancel")
                                                        ])])
                                        )
                                )
                                .await;
                }
                ID_CANCEL => {
                        let _ = component
                                .create_response(
                                        context, 
                                        serenity::CreateInteractionResponse::Message(
                                                serenity::CreateInteractionResponseMessage::new()
                                                        .content("Pinned post cancelled.")
                                                        .ephemeral(true)
                                        )
                                )
                                .await;
                }
                ID_CONFIRM => {
                        let builder = data.pinned_builders.lock().unwrap().get(&channel_id).cloned();
                        if let Some(builder) = builder {
                                let components = builder.build();
                                let target = builder.target_channel;
                                let sender = crate::structs::componentsv2::MessageSender::new(
                                        context.http.clone(), 
                                        data.db.clone()
                                );
                                match sender.send_components_v2(target, components).await {
                                        Ok(_) => {
                                                let _ = component
                                                        .create_response(
                                                                context, 
                                                                serenity::CreateInteractionResponse::Message(
                                                                        serenity::CreateInteractionResponseMessage::new()
                                                                            .content("Pinned post sent~!")
                                                                            .ephemeral(true)
                                                                )
                                                        )
                                                        .await;
                                        }
                                        Err(e) => {
                                                let _ = component
                                                        .create_response(
                                                                context, 
                                                                serenity::CreateInteractionResponse::Message(
                                                                        serenity::CreateInteractionResponseMessage::new()
                                                                                .content(format!("Failed to send: {e}"))
                                                                                .ephemeral(true)
                                                                )
                                                        )
                                                        .await;
                                        }
                                }
                        }
                }
                _ => {}
        }
}

async fn handle_modal(
        data: &Data,
        context: &serenity::Context,
        modal: &serenity::ModalInteraction
) {
        let channel_id = modal.channel_id.get();
        let custom_id = modal.data.custom_id.as_str();

        let get_field = |field: &str| -> Option<String> {
                modal.data.components.iter().find_map(|row| {
                        row.components.iter().find_map(|comp| {
                                if let serenity::ActionRowComponent::InputText(input) = comp {
                                        if input.custom_id == field {
                                                return input.value.clone();
                                        }
                                }
                                None
                        })
                })
        };

        {
                let mut builders = data.pinned_builders.lock().unwrap();
                let Some(builder) = builders.get_mut(&channel_id) else {
                        return;
                };
        
                match custom_id {
                        MODAL_TEXT => {
                                if let Some(content) = get_field(FIELD_CONTENT) {
                                        builder.add_text(&content);
                                }
                        }
                        MODAL_GALLERY => {
                                if let Some(urls) = get_field(FIELD_URLS) {
                                        let urls: Vec<&str> = urls
                                            .split(',')
                                            .map(str::trim)
                                            .filter(|s| !s.is_empty())
                                            .collect();
                                        builder.add_gallery(urls);
                                }
                        }
                        MODAL_SECTION => {
                                if let Some(content) = get_field(FIELD_CONTENT) {
                                        builder.add_section(&content, None);
                                }
                        }
                        MODAL_CONTAINER => {
                                if let Some(accent) = get_field(FIELD_ACCENT) {
                                        if let Ok(color) = accent.trim().parse::<u32>() {
                                                builder.add_container(color, vec![]);
                                        }
                                }
                        }
                        MODAL_BUTTON => {
                                let label = get_field(FIELD_LABEL).unwrap_or_default();
                                let url = get_field(FIELD_URL).unwrap_or_default();
                                if !label.is_empty() && !url.is_empty() {
                                        builder.add_button(&label, &url);
                                }
                        }
                        _ => {}
                }
        }
        let _ = modal
                .create_response(context, serenity::CreateInteractionResponse::Acknowledge)
                .await;
}