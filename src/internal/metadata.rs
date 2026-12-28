use super::Continuation;
use super::common::{Runs, SimpleText};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdatedMetadata {
    pub continuation: Continuation,
    pub actions: Vec<MetadataAction>,
    pub framework_updates: FrameworkUpdates,
}
#[derive(Debug, Deserialize)]
#[serde(rename_all_fields = "camelCase")]
pub enum MetadataAction {
    #[serde(rename = "updateViewershipAction")]
    UpdateViewership { view_count: ViewCountWrapper },
    #[serde(rename = "updateDateTextAction")]
    UpdateDateText { date_text: SimpleText },
    #[serde(rename = "updateTitleAction")]
    UpdateTitle { title: Runs },
    #[serde(rename = "updateDescriptionAction")]
    UpdateDescription { description: Option<Runs> },
}
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ViewCountWrapper {
    pub video_view_count_renderer: ViewCount,
}
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ViewCount {
    pub is_live: bool,
    pub original_view_count: String,
}
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FrameworkUpdates {
    pub entity_batch_update: EntityBatchUpdate,
}
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EntityBatchUpdate {
    pub mutations: Vec<Mutation>,
    pub timestamp: Timestamp,
}
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Mutation {
    pub payload: Payload,
}
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Payload {
    pub like_count_entity: LikeCountEntity,
}
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LikeCountEntity {
    pub like_count_if_indifferent_number: String,
}
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Timestamp {
    pub seconds: String,
    pub nanos: u32,
}
