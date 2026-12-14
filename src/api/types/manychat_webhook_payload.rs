pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ManychatWebhookPayload {
    /// Manychat subscriber id. The Agent stores this as the contact.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscriber_id: Option<ManychatWebhookPayloadSubscriberId>,
    /// The contact's latest message. Empty text is ignored.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_input_text: Option<String>,
}

impl ManychatWebhookPayload {
    pub fn builder() -> ManychatWebhookPayloadBuilder {
        <ManychatWebhookPayloadBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ManychatWebhookPayloadBuilder {
    subscriber_id: Option<ManychatWebhookPayloadSubscriberId>,
    last_input_text: Option<String>,
}

impl ManychatWebhookPayloadBuilder {
    pub fn subscriber_id(mut self, value: ManychatWebhookPayloadSubscriberId) -> Self {
        self.subscriber_id = Some(value);
        self
    }

    pub fn last_input_text(mut self, value: impl Into<String>) -> Self {
        self.last_input_text = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ManychatWebhookPayload`].
    pub fn build(self) -> Result<ManychatWebhookPayload, BuildError> {
        Ok(ManychatWebhookPayload {
            subscriber_id: self.subscriber_id,
            last_input_text: self.last_input_text,
        })
    }
}
