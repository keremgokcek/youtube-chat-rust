use super::author::{Author, convert_to_author};
use crate::internal::{
    common::{HeaderSubtext, Run},
    message::MessageItem,
};
use serde::{Deserialize, Serialize};
use url::Url;

#[derive(Clone, Debug, Eq, Hash, Deserialize, PartialEq, Serialize)]
pub enum Message {
    TextMessage(TextMessage),
    NewMembership(NewMembership),
    UpgradeMembership(UpgradeMembership),
    MembershipMilestone(MembershipMilestone),
    SuperChat(SuperChat),
    SuperSticker(SuperSticker),
    MembershipGift(MembershipGift),
    MembershipClaim(MembershipClaim),
    Engagement(Engagement),

    // Non moderator types
    Placeholder(Placeholder),

    // Moderator only types
    AutoModMessage(AutoModMessage),
    TimeoutMessage(TimeoutMessage),
    BanMessage(BanMessage),
    UnbanMessage(UnbanMessage),
}

#[derive(Clone, Debug, Eq, Hash, Deserialize, PartialEq, Serialize)]
pub enum MessagePart {
    Text(String),
    Emoji(Emoji),
    Link(String),
}

#[derive(Clone, Debug, Eq, Hash, Deserialize, PartialEq, Serialize)]
pub enum Emoji {
    Builtin(String),
    Custom { id: String, url: String, shortcut: String },
}

impl TryFrom<&MessageItem> for Message {
    type Error = ();
    fn try_from(value: &MessageItem) -> Result<Self, Self::Error> {
        Ok(match value {
            MessageItem::TextMessage {
                message,
                author_name,
                author_photo,
                id,
                timestamp_usec,
                author_badges,
                author_external_channel_id,
                deleted_state_message,
            } => {
                let id = id.clone();
                let timestamp = timestamp_usec.parse().unwrap();
                let contents = message.runs.iter().map(MessagePart::from).collect();
                let author = convert_to_author(author_external_channel_id, author_photo, author_name, author_badges);

                if let Some(title) = deleted_state_message.as_ref().map(|s| s.runs.iter().map(MessagePart::from).collect::<Vec<_>>()) {
                    let Some(MessagePart::Text(moderator_username)) = title.get(1).map(|s| s.clone()) else {
                        unreachable!("Unexpected deleted state message format.")
                    };

                    Message::AutoModMessage(AutoModMessage {
                        id: id.clone(),
                        item: TextMessage {
                            author,
                            timestamp,
                            contents,
                            id,
                        },
                        timestamp,
                        title,
                        state: AutoModState::Hidden { moderator_username },
                    })
                } else {
                    Message::TextMessage(TextMessage {
                        author,
                        timestamp,
                        contents,
                        id,
                    })
                }
            }
            MessageItem::MembershipItem {
                author_badges,
                author_external_channel_id,
                author_name,
                author_photo,
                header_primary_text,
                header_subtext,
                message,
                id,
                timestamp_usec,
            } => {
                let author = convert_to_author(author_external_channel_id, author_photo, author_name, author_badges);
                let id = id.to_string();
                let timestamp: u64 = timestamp_usec.parse().unwrap();
                match header_subtext {
                    HeaderSubtext::Single(tier) => {
                        // Milestone
                        let contents: Option<Vec<_>> = message.as_ref().map(|m| m.runs.iter().map(MessagePart::from).collect());
                        let tier = tier.simple_text.clone();
                        let title = header_primary_text.as_ref().unwrap().runs.iter().map(MessagePart::from).collect();
                        Message::MembershipMilestone(MembershipMilestone {
                            author,
                            timestamp,
                            id,
                            tier,
                            contents,
                            title,
                        })
                    }
                    HeaderSubtext::Multiple(runs) => {
                        // New membership
                        let tier = if let Some(a) = runs.runs.get(1)
                            && let Run::Text(b) = a
                        {
                            b.text.clone()
                        } else {
                            unreachable!("Tier not detected on new membership")
                        };
                        let title: Vec<_> = runs.runs.iter().map(MessagePart::from).collect();
                        if let Some(a) = runs.runs.first()
                            && let Run::Text(b) = a
                            && b.text.contains("Upgraded")
                        {
                            Message::UpgradeMembership(UpgradeMembership {
                                author,
                                timestamp,
                                id,
                                tier,
                                title,
                            })
                        } else {
                            Message::NewMembership(NewMembership {
                                author,
                                timestamp,
                                id,
                                tier,
                                title,
                            })
                        }
                    }
                }
            }
            MessageItem::PaidMessage {
                author_badges,
                author_external_channel_id,
                author_name,
                author_name_text_color: _,
                author_photo,
                body_background_color,
                body_text_color: _,
                header_background_color: _,
                header_text_color: _,
                id,
                message,
                purchase_amount_text,
                text_input_background_color: _,
                timestamp_color: _,
                timestamp_usec,
            } => {
                let author = convert_to_author(author_external_channel_id, author_photo, author_name, author_badges);
                let id = id.to_string();
                let timestamp: u64 = timestamp_usec.parse().unwrap();
                let contents: Option<Vec<_>> = message.as_ref().map(|r| r.runs.iter().map(MessagePart::from).collect());
                let (currency, amount): (String, u32) = purchase_amount_text
                    .simple_text
                    .split_at_checked(purchase_amount_text.simple_text.find(|c: char| c.is_ascii_digit()).unwrap())
                    .map(|(c, a)| (c.trim_end().into(), convert_string_to_money(a)))
                    .unwrap();
                let background_color = format!("#{:.2X}", body_background_color & 0xFFFFFF);

                Message::SuperChat(SuperChat {
                    author,
                    id,
                    timestamp,
                    contents,
                    currency,
                    amount,
                    background_color,
                })
            }
            MessageItem::PaidSticker {
                author_badges,
                author_external_channel_id,
                author_name,
                author_name_text_color: _,
                author_photo,
                background_color,
                money_chip_background_color: _,
                money_chip_text_color: _,
                id,
                purchase_amount_text,
                sticker,
                timestamp_usec,
            } => {
                let author = convert_to_author(author_external_channel_id, author_photo, author_name, author_badges);
                let id = id.to_string();
                let timestamp: u64 = timestamp_usec.parse().unwrap();
                let (currency, amount): (String, u32) = purchase_amount_text
                    .simple_text
                    .split_at_checked(purchase_amount_text.simple_text.find(|c: char| c.is_ascii_digit()).unwrap())
                    .map(|(c, a)| (c.trim_end().into(), convert_string_to_money(a)))
                    .unwrap();
                let background_color = format!("#{:.2X}", background_color & 0xFFFFFF);
                let sticker_url = format!("https:{}", sticker.thumbnails.last().unwrap().url.clone());

                Message::SuperSticker(SuperSticker {
                    author,
                    id,
                    timestamp,
                    currency,
                    amount,
                    background_color,
                    sticker_url,
                })
            }
            MessageItem::SponsorshipsGiftPurchase {
                author_external_channel_id,
                header,
                id,
                timestamp_usec,
            } => {
                let renderer = &header.live_chat_sponsorships_header_renderer;
                let id = id.to_string();
                let timestamp: u64 = timestamp_usec.parse().unwrap();
                let author = convert_to_author(author_external_channel_id, &renderer.author_photo, &renderer.author_name, &renderer.author_badges);
                let contents: Vec<_> = renderer.primary_text.runs.iter().map(MessagePart::from).collect();
                let amount: u16 = if let Some(a) = contents.get(1)
                    && let MessagePart::Text(b) = a
                {
                    b.parse().unwrap()
                } else {
                    unreachable!("Membership gift without gift amount");
                };
                Message::MembershipGift(MembershipGift {
                    amount,
                    author,
                    contents,
                    id,
                    timestamp,
                })
            }
            MessageItem::SponsorshipsGiftRedemption {
                author_badges,
                author_external_channel_id,
                author_name,
                author_photo,
                id,
                message,
                timestamp_usec,
            } => {
                let id = id.to_string();
                let timestamp: u64 = timestamp_usec.parse().unwrap();
                let author = convert_to_author(author_external_channel_id, author_photo, author_name, author_badges);
                let contents: Vec<MessagePart> = message.runs.iter().map(MessagePart::from).collect();
                Message::MembershipClaim(MembershipClaim {
                    author,
                    contents,
                    id,
                    timestamp,
                })
            }
            MessageItem::ViewerEngagementMessage { id, message } => {
                let id = id.to_string();
                let contents: Vec<MessagePart> = message.runs.iter().map(MessagePart::from).collect();
                Message::Engagement(Engagement { id, contents })
            }
            MessageItem::Placeholder { id, timestamp_usec } => Message::Placeholder(Placeholder {
                id: id.to_string(),
                timestamp: timestamp_usec.parse().unwrap(),
            }),
            MessageItem::AutoModMessage {
                id,
                timestamp_usec,
                auto_moderated_item,
                header_text,
            } => {
                let id = id.to_string();
                let auto_mod_item = auto_moderated_item.as_ref().try_into()?;
                let timestamp = timestamp_usec.parse().unwrap();
                let title = header_text.runs.iter().map(MessagePart::from).collect();
                let state = AutoModState::Waiting;

                let Message::TextMessage(item) = auto_mod_item else {
                    unreachable!("AutoModMessage without TextMessage")
                };

                Message::AutoModMessage(AutoModMessage {
                    id,
                    item,
                    timestamp,
                    title,
                    state,
                })
            }
            MessageItem::ModerationMessage { id, message, timestamp_usec } => {
                let id = id.to_string();
                let timestamp: u64 = timestamp_usec.parse().unwrap();
                let contents: Vec<MessagePart> = message.runs.iter().map(MessagePart::from).collect();
                match contents.as_slice() {
                    // Case: Timeout (at least 5 elements, looking at index 0, 2, and 4)
                    [MessagePart::Text(target), _, MessagePart::Text(mod_name), _, MessagePart::Text(timeout), ..] => Message::TimeoutMessage(TimeoutMessage {
                        id,
                        timestamp,
                        target_username: target.into(),
                        moderator_username: mod_name.into(),
                        timeout_secs: match timeout.strip_suffix("K") {
                            Some(t) => (t.parse::<f32>().unwrap() * 1000f32) as u32,
                            None => timeout.parse().unwrap(),
                        },
                    }),
                    // Case: Unban or Ban (at least 3 elements, looking at index 0, 1, and 2)
                    [MessagePart::Text(target), MessagePart::Text(action), MessagePart::Text(mod_name), ..] => {
                        let common = (target.into(), mod_name.into());

                        if action.contains("unhidden") {
                            Message::UnbanMessage(UnbanMessage {
                                id,
                                timestamp,
                                target_username: common.0,
                                moderator_username: common.1,
                            })
                        } else {
                            Message::BanMessage(BanMessage {
                                id,
                                timestamp,
                                target_username: common.0,
                                moderator_username: common.1,
                            })
                        }
                    }
                    _ => panic!("Unexpected ModerationMessage structure"),
                }
            }
            MessageItem::Unknown(v) => {
                eprintln!("[TODO] Unsupported message type: {v:?}");
                return Err(());
            }
        })
    }
}

impl From<&Run> for MessagePart {
    fn from(value: &Run) -> Self {
        match value {
            Run::Text(t) => {
                if let Some(n) = &t.navigation_endpoint
                    && let Some(u) = &n.url_endpoint
                {
                    if u.url.starts_with("https://www.youtube.com/redirect") {
                        MessagePart::Link(Url::parse(&u.url).unwrap().query_pairs().find(|(k, _)| k == "q").map(|(_, v)| v.into_owned()).unwrap())
                    } else {
                        MessagePart::Link(u.url.clone())
                    }
                } else {
                    MessagePart::Text(t.text.clone())
                }
            }
            Run::Emoji { emoji } => MessagePart::Emoji(
                if let Some(is_custom_emoji) = emoji.is_custom_emoji
                    && is_custom_emoji
                {
                    Emoji::Custom {
                        id: emoji.emoji_id.clone(),
                        url: emoji.image.thumbnails.last().unwrap().url.clone(),
                        shortcut: emoji.shortcuts.as_ref().and_then(|e| e.last()).unwrap().into(),
                    }
                } else {
                    Emoji::Builtin(emoji.emoji_id.clone())
                },
            ),
        }
    }
}

// Individual types

#[derive(Clone, Debug, Eq, Hash, Deserialize, PartialEq, Serialize)]
pub struct TextMessage {
    pub author: Author,
    pub timestamp: u64,
    pub contents: Vec<MessagePart>,
    pub id: String,
}

#[derive(Clone, Debug, Eq, Hash, Deserialize, PartialEq, Serialize)]
pub struct Engagement {
    pub id: String,
    /// Automated welcome message or poll result message
    pub contents: Vec<MessagePart>,
}

#[derive(Clone, Debug, Eq, Hash, Deserialize, PartialEq, Serialize)]
pub struct NewMembership {
    pub author: Author,
    pub timestamp: u64,
    pub id: String,
    /// Membership tier
    pub tier: String,
    /// Welcome message sent by YouTube (Welcome to Destekçi!)
    pub title: Vec<MessagePart>,
}

#[derive(Clone, Debug, Eq, Hash, Deserialize, PartialEq, Serialize)]
pub struct UpgradeMembership {
    pub author: Author,
    pub timestamp: u64,
    pub id: String,
    /// Membership tier
    pub tier: String,
    /// Welcome message sent by YouTube (Welcome to Destekçi!)
    pub title: Vec<MessagePart>,
}

#[derive(Clone, Debug, Eq, Hash, Deserialize, PartialEq, Serialize)]
pub struct MembershipMilestone {
    pub author: Author,
    pub timestamp: u64,
    pub id: String,
    /// Membership tier
    pub tier: String,
    /// Milestone message if provided by user
    pub contents: Option<Vec<MessagePart>>,
    /// Automated milestone message (Member for 18 months)
    pub title: Vec<MessagePart>,
}

#[derive(Clone, Debug, Eq, Hash, Deserialize, PartialEq, Serialize)]
pub struct SuperChat {
    pub author: Author,
    pub id: String,
    pub timestamp: u64,
    /// Superchat message
    pub contents: Option<Vec<MessagePart>>,
    pub currency: String,
    pub amount: u32,
    pub background_color: String,
}

#[derive(Clone, Debug, Eq, Hash, Deserialize, PartialEq, Serialize)]
pub struct SuperSticker {
    pub author: Author,
    pub id: String,
    pub timestamp: u64,
    pub currency: String,
    pub amount: u32,
    pub background_color: String,
    /// Sticker image URL
    pub sticker_url: String,
}

#[derive(Clone, Debug, Eq, Hash, Deserialize, PartialEq, Serialize)]
pub struct MembershipGift {
    /// Amount of membership gifts
    pub amount: u16,
    pub author: Author,
    /// Automated YouTube message (Sent 1 Tugay Aloğlu gift memberships)
    pub contents: Vec<MessagePart>,
    pub id: String,
    pub timestamp: u64,
}

#[derive(Clone, Debug, Eq, Hash, Deserialize, PartialEq, Serialize)]
pub struct MembershipClaim {
    pub author: Author,
    /// Automated YouTube message (received a gift membership by @mkerem0)
    pub contents: Vec<MessagePart>,
    pub id: String,
    pub timestamp: u64,
}

/// Non moderator item (used for automod detected messages if they later get approved)
#[derive(Clone, Debug, Eq, Hash, Deserialize, PartialEq, Serialize)]
pub struct Placeholder {
    pub id: String,
    pub timestamp: u64,
}

// Moderator only types

#[derive(Clone, Debug, Eq, Hash, Deserialize, PartialEq, Serialize)]
pub enum AutoModState {
    Waiting,
    Hidden { moderator_username: String },
}
#[derive(Clone, Debug, Eq, Hash, Deserialize, PartialEq, Serialize)]
pub struct AutoModMessage {
    pub id: String,
    /// Target message that is detected by AutoMod
    pub item: TextMessage,
    pub timestamp: u64,
    /// Reason (This message is held for review.)
    pub title: Vec<MessagePart>,
    pub state: AutoModState,
}
#[derive(Clone, Debug, Eq, Hash, Deserialize, PartialEq, Serialize)]
pub struct TimeoutMessage {
    pub id: String,
    pub timestamp: u64,
    /// Timed out username
    pub target_username: String,
    /// Username of the moderator that timed out the target
    pub moderator_username: String,
    /// Timeout amount by seconds
    pub timeout_secs: u32,
}
#[derive(Clone, Debug, Eq, Hash, Deserialize, PartialEq, Serialize)]
pub struct BanMessage {
    pub id: String,
    pub timestamp: u64,
    /// Banned username
    pub target_username: String,
    /// Username of the moderator that banned the target
    pub moderator_username: String,
}
#[derive(Clone, Debug, Eq, Hash, Deserialize, PartialEq, Serialize)]
pub struct UnbanMessage {
    pub id: String,
    pub timestamp: u64,
    /// Unbanned username
    pub target_username: String,
    /// Username of the moderator that unbanned the target
    pub moderator_username: String,
}

// Helper functions

fn convert_string_to_money(amount: &str) -> u32 {
    let amount = amount.replace(",", "");

    match amount.split_once('.') {
        Some((full, sub)) => match sub.len() {
            2 => full.parse::<u32>().unwrap() * 100 + sub.parse::<u32>().unwrap(),
            _ => unreachable!("Unexpected subunit size ({}) for money: {}", sub.len(), amount),
        },
        _ => amount.parse::<u32>().unwrap() * 100,
    }
}
