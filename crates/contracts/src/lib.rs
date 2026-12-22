use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CartLine {
    pub variant_id: String,
    pub quantity: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuoteRequest {
    pub store_id: String,
    pub items: Vec<CartLine>,
    pub fulfillment: String,
    pub area_id: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recipient {
    pub name: String,
    pub phone: String,
    pub address: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pin: Option<DeliveryPin>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeliveryPin {
    pub latitude: f64,
    pub longitude: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateOrder {
    pub store_id: String,
    pub items: Vec<CartLine>,
    pub fulfillment: String,
    pub area_id: Option<String>,
    pub recipient: Recipient,
    pub quote_fingerprint: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Transition {
    pub action: Option<String>,
    pub reason: Option<String>,
    pub confirmed: Option<bool>,
    pub version: i64,
}
